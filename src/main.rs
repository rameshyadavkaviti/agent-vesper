mod agent;
mod cognition;
mod market;
mod github_skills;
mod reasoning;
mod risk;
mod signer;
mod skills;
mod store;
mod strategy;
mod tx_policy;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query, State},
    http::{HeaderMap, StatusCode, header},
    routing::{get, post},
};
use axum::response::Html;
use agent::AgentEngine;
use cognition::{CognitionEngine, ExperienceInput, KnowledgeDocument};
use market::{CandleResolution, MarketClient, MarketFeatures, USDC_ISSUER};
use github_skills::Discovery;
use risk::{RiskInput, RiskPolicy};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use signer::SignerClient;
use skills::{SkillEngine, SkillManifest};
use std::{env, sync::Arc, time::Instant};
use store::EventStore;
use subtle::ConstantTimeEq;
use tx_policy::{TransactionIntent, validate_intent};

#[derive(Clone)]
struct AppState {
    token: Option<String>,
    service: String,
    store: EventStore,
    market: MarketClient,
    kill_switch_active: bool,
    signer: SignerClient,
    skills: SkillEngine,
    discovery: Discovery,
    cognition: CognitionEngine,
    agent: AgentEngine,
    started: Instant,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewEvent {
    event_type: String,
    summary: String,
    #[serde(default = "default_source")]
    source: String,
    #[serde(default = "default_outcome")]
    outcome: String,
}
fn default_source() -> String {
    "runtime".into()
}
fn default_outcome() -> String {
    "observed".into()
}

#[derive(Deserialize)]
struct EventQuery {
    #[serde(default = "default_limit")]
    limit: u32,
}
fn default_limit() -> u32 {
    50
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: String,
}

fn parse_kill_switch(value: Option<&str>) -> bool {
    !matches!(value, Some(v) if v.eq_ignore_ascii_case("false"))
}

async fn panel() -> Html<&'static str> {
    Html(r##"<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>VESPER Monitor</title><style>body{font:16px system-ui;max-width:1000px;margin:2rem auto;padding:0 1rem;background:#101820;color:#e8f0f2}input,button{padding:.65rem;margin:.25rem;background:#22333b;color:#fff;border:1px solid #58727c;border-radius:6px}button{cursor:pointer}pre{white-space:pre-wrap;background:#17252b;padding:1rem;border-radius:8px}</style><h1>VESPER Monitor</h1><p>Discovery content is untrusted. The Agent is observation/shadow only; no transactions are submitted.</p><label>Bearer token (kept in this tab only) <input id="token" type="password" autocomplete="off"></label><button onclick="refresh()">Refresh</button><button onclick="syncNow()">Sync Skills</button><button onclick="cycle()">Run shadow cycle</button><button onclick="control(true)">Pause Agent</button><button onclick="control(false)">Resume Agent</button><p id="msg"></p><h2>GitHub Skills</h2><pre id="discovery"></pre><h2>Shadow Agent status and decisions</h2><pre id="agent"></pre><script>const auth=()=>({Authorization:'Bearer '+document.querySelector('#token').value});async function get(path){let r=await fetch(path,{headers:auth()});return r.ok?await r.json():{error:'HTTP '+r.status}}async function refresh(){let [d,a,x]=await Promise.all([get('/v1/skills/discovery'),get('/v1/agent/status'),get('/v1/agent/decisions?limit=20')]);document.querySelector('#discovery').textContent=JSON.stringify(d,null,2);document.querySelector('#agent').textContent=JSON.stringify({status:a,history:x},null,2)}async function syncNow(){let r=await fetch('/v1/skills/discovery',{method:'POST',headers:auth()});document.querySelector('#msg').textContent='Skill sync HTTP '+r.status;await refresh()}async function cycle(){let r=await fetch('/v1/agent/cycle',{method:'POST',headers:auth()});document.querySelector('#msg').textContent='Shadow cycle HTTP '+r.status;await refresh()}async function control(paused){let r=await fetch('/v1/agent/control',{method:'POST',headers:{...auth(),'Content-Type':'application/json'},body:JSON.stringify({paused})});document.querySelector('#msg').textContent='Agent control HTTP '+r.status;await refresh()}</script>"##)
}

fn authorize(headers: &HeaderMap, expected: Option<&str>) -> Result<(), StatusCode> {
    let Some(expected) = expected else {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Some(value) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let Some(supplied) = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    if supplied.is_empty()
        || supplied.len() != expected.len()
        || !bool::from(supplied.as_bytes().ct_eq(expected.as_bytes()))
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(())
}

fn valid_event(event: &NewEvent) -> bool {
    (2..=80).contains(&event.event_type.len())
        && event
            .event_type
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
        && !event.summary.trim().is_empty()
        && event.summary.len() <= 500
        && !event.source.trim().is_empty()
        && event.source.len() <= 80
        && matches!(
            event.outcome.as_str(),
            "observed" | "success" | "failure" | "warning" | "unknown"
        )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillEnableRequest {
    skill_id: String,
    version: String,
    enabled: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillExecuteRequest {
    skill_id: String,
    version: String,
    idempotency_key: String,
    input: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CognitionRecallRequest {
    query: String,
    #[serde(default = "default_cognition_limit")]
    limit: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentControlRequest { paused: bool }

#[derive(Deserialize)]
struct AgentDecisionQuery { #[serde(default="default_agent_limit")] limit:u32 }
fn default_agent_limit()->u32{25}
fn default_cognition_limit() -> usize { 8 }

fn cognition_error_status(error: &str) -> StatusCode {
    if error.starts_with("storage:") { StatusCode::SERVICE_UNAVAILABLE }
    else { StatusCode::UNPROCESSABLE_ENTITY }
}

async fn cognition_knowledge_ingest(
    State(s): State<Arc<AppState>>, h: HeaderMap, Json(document): Json<KnowledgeDocument>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let cognition = s.cognition.clone();
    let result = tokio::task::spawn_blocking(move || cognition.ingest(document))
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| { tracing::warn!(%error, "knowledge ingestion rejected"); cognition_error_status(&error) })?;
    let status = if result.replayed { StatusCode::OK } else { StatusCode::CREATED };
    let payload = serde_json::to_value(result).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((status, Json(payload)))
}

async fn cognition_recall(
    State(s): State<Arc<AppState>>, h: HeaderMap, Json(request): Json<CognitionRecallRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let cognition = s.cognition.clone();
    let context = tokio::task::spawn_blocking(move || cognition.recall(&request.query, request.limit))
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| { tracing::warn!(%error, "cognitive recall failed"); cognition_error_status(&error) })?;
    Ok(Json(serde_json::to_value(context).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?))
}

async fn cognition_record_experience(
    State(s): State<Arc<AppState>>, h: HeaderMap, Json(input): Json<ExperienceInput>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let cognition = s.cognition.clone();
    let result = tokio::task::spawn_blocking(move || cognition.record_experience(input))
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| { tracing::warn!(%error, "experience recording rejected"); cognition_error_status(&error) })?;
    let status = if result.replayed { StatusCode::OK } else { StatusCode::CREATED };
    let payload = serde_json::to_value(result).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((status, Json(payload)))
}

async fn cognition_metrics(
    State(s): State<Arc<AppState>>, h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let cognition = s.cognition.clone();
    let metrics = tokio::task::spawn_blocking(move || cognition.metrics())
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| { tracing::error!(%error, "cognitive metrics query failed"); cognition_error_status(&error) })?;
    Ok(Json(serde_json::to_value(metrics).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?))
}

async fn run_shadow_cycle(s: Arc<AppState>) -> Result<Value, StatusCode> {
    if s.agent.paused().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)? {
        return Ok(json!({"paused":true,"mode":"shadow","submitted":false}));
    }
    let snapshot = s.market.xlm_usdc().await.map_err(|error| {
        tracing::warn!(%error, "shadow agent market observation failed");
        StatusCode::BAD_GATEWAY
    })?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let stale = now.saturating_sub(snapshot.retrieved_at_unix_ms as i64) > 120_000;
    let mut market = serde_json::to_value(snapshot).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    market["stale"] = json!(stale);

    let (portfolio, portfolio_complete) = match env::var("STELLAR_ACCOUNT_PUBLIC_KEY") {
        Ok(account_id) => match s.market.account_snapshot(&account_id).await {
            Ok(account) => {
                let unpriced: Vec<_> = account.balances.iter().filter(|b| {
                    b.asset_type != "native"
                        && !(b.asset_code.as_deref() == Some("USDC")
                            && b.asset_issuer.as_deref() == Some(USDC_ISSUER))
                }).map(|b| json!({"asset_type":b.asset_type,"asset_code":b.asset_code,"asset_issuer":b.asset_issuer,"balance":b.balance})).collect();
                let portfolio = json!({
                    "account_id":account.account_id,
                    "sequence":account.sequence,
                    "last_modified_ledger":account.last_modified_ledger,
                    "retrieved_at_unix_ms":account.retrieved_at_unix_ms,
                    "balances":account.balances,
                    "unpriced_assets":unpriced,
                    "coverage":"incomplete_claimables_liquidity_pools_and_soroban_not_observed"
                });
                (portfolio, false)
            }
            Err(error) => {
                tracing::warn!(%error, "shadow agent wallet observation unavailable");
                (json!({"status":"unavailable"}), false)
            }
        },
        Err(_) => (json!({"status":"account_identity_not_configured"}), false),
    };

    let resolution = CandleResolution::parse("1h").expect("1h is a built-in resolution");
    let store = s.store.clone();
    let watermark = tokio::task::spawn_blocking(move || store.candle_watermark(resolution.millis))
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let end = now.div_euclid(resolution.millis) * resolution.millis;
    let start = watermark
        .unwrap_or_else(|| end.saturating_sub(resolution.max_window_ms))
        .saturating_sub(2 * resolution.millis)
        .max(0);
    let (strategy_status, candidate_signal, strategy_report) =
        match s.market.trade_candles(resolution, start, end).await {
            Ok(candles) => {
                let store = s.store.clone();
                let observed_at = now;
                let persisted = candles.clone();
                tokio::task::spawn_blocking(move || {
                    store.upsert_candles(&persisted, resolution.millis, end, observed_at)
                })
                .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
                let store = s.store.clone();
                let history = tokio::task::spawn_blocking(move || {
                    store.latest_candles(resolution.millis, 2_000)
                })
                .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
                let signal = if history.len() >= 20 {
                    let fast = history[history.len() - 5..].iter().map(|c| c.close).sum::<f64>() / 5.0;
                    let slow = history[history.len() - 20..].iter().map(|c| c.close).sum::<f64>() / 20.0;
                    if fast > slow { "candidate_long" } else { "candidate_flat_or_exit" }
                } else { "insufficient_history" };
                let report = crate::strategy::walk_forward_validate(&history, 3, 100.0, 0.1, 10.0, 5.0)
                    .ok()
                    .and_then(|r| serde_json::to_value(r).ok());
                let status = if report.is_some() { "walk_forward_evaluated" } else { "insufficient_history_or_validation_error" };
                (status, signal, report.unwrap_or(Value::Null))
            }
            Err(error) => {
                tracing::warn!(%error, "shadow agent candle evaluation unavailable");
                ("market_history_unavailable", "abstain", Value::Null)
            }
        };

    let cognition = s.cognition.clone();
    let retrieved = tokio::task::spawn_blocking(move || {
        cognition.recall("XLM USDC current market liquidity spread risk evidence and strategy readiness", 8)
    })
    .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::warn!(%error, "shadow agent cognition retrieval failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    let context = json!({
        "retrieval": retrieved,
        "portfolio_observation": portfolio,
        "portfolio_coverage_complete": portfolio_complete,
        "strategy_status": strategy_status,
        "candidate_signal": candidate_signal,
        "walk_forward_report": strategy_report,
        "candidate_is_not_authorization": true
    });
    let mut checks = Vec::new();
    if s.kill_switch_active { checks.push("global_kill_switch_active".to_string()) }
    if !RiskPolicy::default().live_execution_enabled { checks.push("risk_policy_live_execution_disabled".to_string()) }
    if !portfolio_complete { checks.push("portfolio_coverage_incomplete_or_unavailable".to_string()) }
    let agent = s.agent.clone();
    let decision = tokio::task::spawn_blocking(move || agent.record_shadow_decision(now, market, context, checks))
        .await.map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "shadow agent decision persistence failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    serde_json::to_value(decision).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn agent_status(State(s):State<Arc<AppState>>,h:HeaderMap)->Result<Json<Value>,StatusCode>{
    authorize(&h,s.token.as_deref())?;
    let agent=s.agent.clone();let status=tokio::task::spawn_blocking(move||agent.status()).await.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(serde_json::to_value(status).map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?))
}
async fn agent_decisions(State(s):State<Arc<AppState>>,h:HeaderMap,Query(q):Query<AgentDecisionQuery>)->Result<Json<Value>,StatusCode>{
    authorize(&h,s.token.as_deref())?;if !(1..=100).contains(&q.limit){return Err(StatusCode::BAD_REQUEST)}
    let agent=s.agent.clone();let rows=tokio::task::spawn_blocking(move||agent.recent(q.limit as usize)).await.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?;Ok(Json(json!({"decisions":rows,"mode":"shadow","submitted":false})))
}
async fn agent_control(State(s):State<Arc<AppState>>,h:HeaderMap,Json(req):Json<AgentControlRequest>)->Result<Json<Value>,StatusCode>{
    authorize(&h,s.token.as_deref())?;let agent=s.agent.clone();tokio::task::spawn_blocking(move||agent.set_paused(req.paused)).await.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?.map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?;Ok(Json(json!({"updated":true,"paused":req.paused,"mode":"shadow"})))
}
async fn agent_cycle(State(s):State<Arc<AppState>>,h:HeaderMap)->Result<Json<Value>,StatusCode>{authorize(&h,s.token.as_deref())?;Ok(Json(run_shadow_cycle(s).await?))}

async fn skills_list(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let items = s
        .skills
        .list()
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(json!({"skills":items})))
}
async fn discovery_status(State(s): State<Arc<AppState>>, h: HeaderMap) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let status=s.discovery.status().map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?;
    let skills=s.discovery.list(100).map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(json!({"status":status,"skills":skills,"execution":"discovered GitHub content is never executable"})))
}
async fn discovery_sync(State(s): State<Arc<AppState>>, h: HeaderMap) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let added=s.discovery.sync().await.map_err(|e|{tracing::warn!(error=%e,"GitHub Skill sync failed");StatusCode::BAD_GATEWAY})?;
    Ok(Json(json!({"synchronized":true,"new_versions":added,"status":s.discovery.status().map_err(|_|StatusCode::SERVICE_UNAVAILABLE)?})))
}
async fn skills_register(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(m): Json<SkillManifest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    s.skills.register(&m).map_err(|e| {
        tracing::warn!(error=%e,"skill registration rejected");
        StatusCode::BAD_REQUEST
    })?;
    Ok(Json(
        json!({"registered":true,"skill_id":m.id,"version":m.version,"enabled":false}),
    ))
}
async fn skills_enable(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(req): Json<SkillEnableRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    s.skills
        .set_enabled(&req.skill_id, &req.version, req.enabled)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(Json(
        json!({"updated":true,"skill_id":req.skill_id,"version":req.version,"enabled":req.enabled}),
    ))
}
async fn skills_execute(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(req): Json<SkillExecuteRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let result = s
        .skills
        .execute(
            &req.skill_id,
            &req.version,
            &req.idempotency_key,
            &req.input,
        )
        .map_err(|e| {
            tracing::warn!(error=%e,"skill execution rejected");
            if e == "skill_version_not_found" {
                StatusCode::NOT_FOUND
            } else if e == "skill_disabled" {
                StatusCode::CONFLICT
            } else {
                StatusCode::UNPROCESSABLE_ENTITY
            }
        })?;
    Ok(Json(
        serde_json::to_value(result).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    ))
}

async fn root() -> Json<Value> {
    Json(json!({"service":"VESPER","runtime":"online","health":"/health"}))
}
async fn health(State(s): State<Arc<AppState>>) -> Json<Health> {
    Json(Health {
        status: "ok",
        service: s.service.clone(),
    })
}
async fn identity(State(s): State<Arc<AppState>>, h: HeaderMap) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    Ok(Json(json!({
        "name":"VESPER", "role":"Autonomous intelligence and operations runtime",
        "version":env!("CARGO_PKG_VERSION"),
        "operating_principle":"SURVIVE. BUILD. DISCOVER. EXECUTE. VERIFY. LEARN. COMPOUND."
    })))
}
async fn status(State(s): State<Arc<AppState>>, h: HeaderMap) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    Ok(Json(json!({
        "service":"VESPER","runtime":"online","uptime_seconds":s.started.elapsed().as_secs(),
        "storage":"sqlite","capabilities_enabled":["health","identity","audit_log","market_data","stellar_orderbook","historical_candles","stellar_asset_catalogue","market_features","multi_timeframe_analysis","evidence_store","paper_backtesting","walk_forward_validation","risk_policy","wallet_read","portfolio_observation","transaction_intent_validation","skill_registry","skill_runtime","github_skill_discovery","cognitive_knowledge","signal_linked_experience_memory","goal_retrieval","shadow_agent_cycle"],
        "capabilities_disabled":["autonomous_research","live_strategy_execution","transaction_submission"],
        "financial_execution":"locked","kill_switch_active":s.kill_switch_active,"wallet_connected":false
    })))
}
async fn capabilities(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    Ok(Json(json!({
        "principle":"Capability does not imply authority. External actions require separate policy and approval.",
        "items":[
            {"id":"health","name":"Service health","enabled":true,"stage":"operational","authority":"none"},
            {"id":"identity","name":"VESPER identity","enabled":true,"stage":"operational","authority":"none"},
            {"id":"audit_log","name":"Append-only operational event log","enabled":true,"stage":"operational","authority":"internal-write"},
            {"id":"evidence_store","name":"Source-linked normalized evidence store","enabled":true,"stage":"implemented","authority":"internal-write-read"},
            {"id":"skill_registry","name":"Versioned built-in Skill registry","enabled":true,"stage":"implemented","authority":"authenticated-control"},
            {"id":"skill_runtime","name":"Allowlisted bounded Skill runtime","enabled":true,"stage":"initial","authority":"core.read-only"},
            {"id":"cognitive_knowledge","name":"Versioned provenance-aware knowledge ingestion and retrieval","enabled":true,"stage":"implemented","authority":"authenticated-internal-memory"},
            {"id":"signal_linked_experience_memory","name":"Outcome memory linked to caller-supplied evaluator signals","enabled":true,"stage":"implemented","authority":"authenticated-internal-memory"},
            {"id":"goal_retrieval","name":"Goal-directed knowledge and enabled Skill context assembly","enabled":true,"stage":"implemented","authority":"recommendation-only-no-execution"},
            {"id":"github_skill_discovery","name":"Persistent GitHub Skill specification discovery","enabled":true,"stage":"limited","authority":"untrusted-knowledge-only"},
            {"id":"shadow_agent_cycle","name":"Persistent market observation, cognition retrieval, and fail-closed shadow decisions","enabled":true,"stage":"limited","authority":"observation-and-decision-log-only"},
            {"id":"research","name":"Research and evidence synthesis","enabled":false,"stage":"planned","authority":"read-only-when-integrated"},
            {"id":"market_data","name":"XLM/USDC Stellar market data and historical candles","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"market_features","name":"Deterministic market feature extraction","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"market_analysis","name":"Multi-timeframe descriptive analysis","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"paper_backtesting","name":"Deterministic historical paper backtesting","enabled":true,"stage":"implemented","authority":"simulation-only"},
            {"id":"walk_forward_validation","name":"Chronological out-of-sample strategy validation","enabled":true,"stage":"implemented","authority":"simulation-only"},
            {"id":"risk_policy","name":"Hypothetical order risk checks","enabled":true,"stage":"implemented","authority":"simulation-only"},
            {"id":"stellar_read","name":"Stellar Horizon public data read","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"stellar_assets","name":"Paginated Stellar asset catalogue scanner","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"stellar_operations","name":"Incremental global Stellar operations scanner","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"stellar_liquidity_pools","name":"Paginated Stellar liquidity pool scanner","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"historical_candles","name":"Incremental XLM/USDC trade aggregations","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"wallet_read","name":"Stellar account observation by public key","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"portfolio_observation","name":"XLM/USDC valued wallet subset and concentration","enabled":true,"stage":"implemented","authority":"read-only"},
            {"id":"transaction_intent_validation","name":"XLM/USDC transaction intent validation","enabled":true,"stage":"implemented","authority":"validation-only-no-signing"},
            {"id":"wallet_signing","name":"Transaction signing","enabled":false,"stage":"locked","authority":"explicit-transaction-approval-required"},
            {"id":"trade_execution","name":"Trade and asset execution","enabled":false,"stage":"locked","authority":"explicit-transaction-approval-required"},
            {"id":"skill_discovery","name":"GitHub Skill discovery and validation","enabled":false,"stage":"planned","authority":"repository-read-only"},
            {"id":"scheduler","name":"Scheduled autonomous workflows","enabled":false,"stage":"planned","authority":"bounded-by-policy"},
            {"id":"external_actions","name":"External side-effecting actions","enabled":false,"stage":"locked","authority":"explicit-approval-required"}
        ]
    })))
}
async fn create_event(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(e): Json<NewEvent>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    authorize(&h, s.token.as_deref())?;
    if !valid_event(&e) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let store = s.store.clone();
    let event = tokio::task::spawn_blocking(move || {
        store.append(&e.event_type, &e.summary, &e.source, &e.outcome)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "event persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok((StatusCode::CREATED, Json(json!({"event":event}))))
}
async fn market_xlm_usdc(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let snapshot = s.market.xlm_usdc().await.map_err(|error| {
        tracing::warn!(%error, "Stellar XLM/USDC order-book retrieval failed");
        StatusCode::BAD_GATEWAY
    })?;
    let summary = format!(
        "XLM/USDC snapshot: mid={:?}, spread_bps={:?}, bids={}, asks={}",
        snapshot.mid_price, snapshot.spread_bps, snapshot.bid_levels, snapshot.ask_levels
    );
    let store = s.store.clone();
    tokio::task::spawn_blocking(move || {
        store.append(
            "market.snapshot",
            &summary,
            "stellar_horizon_order_book",
            "observed",
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "market snapshot audit persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(
        serde_json::to_value(snapshot).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    ))
}

#[derive(Deserialize)]
struct CandleQuery {
    resolution: String,
    start_time: Option<i64>,
    end_time: Option<i64>,
    #[serde(default = "default_candle_limit")]
    limit: u32,
}
fn default_candle_limit() -> u32 {
    2000
}

#[derive(Deserialize)]
struct AssetScanQuery {
    limit: Option<u32>,
}

#[derive(Deserialize)]
struct EvidenceQuery {
    #[serde(default = "default_evidence_limit")]
    limit: u32,
}
fn default_evidence_limit() -> u32 {
    100
}

#[derive(Deserialize)]
struct FeatureQuery {
    resolution: Option<String>,
    lookback: Option<u32>,
}

#[derive(Deserialize)]
struct BacktestQuery {
    resolution: Option<String>,
    lookback: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct SignRequest {
    intent: TransactionIntent,
    transaction_xdr: String,
}

async fn signer_status(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    match s.signer.status().await {
        Ok(status) => Ok(Json(
            json!({"available":true,"signer":status,"submission":"disabled"}),
        )),
        Err(_) => Ok(Json(
            json!({"available":false,"signing":"unavailable","submission":"disabled"}),
        )),
    }
}

async fn sign_transaction(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(request): Json<SignRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    if s.kill_switch_active {
        return Err(StatusCode::LOCKED);
    }
    let expected_source =
        env::var("STELLAR_ACCOUNT_PUBLIC_KEY").map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let market = s
        .market
        .xlm_usdc()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let mid = market.mid_price.ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let validation = validate_intent(
        &request.intent,
        &expected_source,
        mid,
        now,
        &RiskPolicy::default(),
    );
    if !validation.valid_for_signer_review {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let store = s.store.clone();
    let evidence_ids = request.intent.evidence_ids.clone();
    let complete = tokio::task::spawn_blocking(move || {
        store.evidence_bundle_is_fresh(&evidence_ids, now, 120_000)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    if !complete {
        return Err(StatusCode::LOCKED);
    }
    let intent =
        serde_json::to_value(&request.intent).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let signed = s
        .signer
        .sign(&intent, &request.transaction_xdr)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "isolated signer rejected or unavailable");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    if signed.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let audit = json!({
        "intent_id":request.intent.intent_id,
        "transaction_hash":signed.get("transaction_hash"),
        "signer_public_key":signed.get("signer_public_key"),
        "sequence":signed.get("sequence"),
        "signed_at_unix_ms":now,
        "submitted":false
    });
    let store = s.store.clone();
    let intent_id = request.intent.intent_id.clone();
    let inserted = tokio::task::spawn_blocking(move || {
        store.record_evidence_once(
            "transaction.signed",
            "vesper_isolated_signer",
            &intent_id,
            Some(now),
            now,
            &audit,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    if !inserted {
        return Err(StatusCode::CONFLICT);
    }
    Ok(Json(
        json!({"signed":signed,"submitted":false,"execution_authority":"signing only; submission disabled"}),
    ))
}

async fn validate_transaction_intent(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(intent): Json<TransactionIntent>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let expected_source =
        env::var("STELLAR_ACCOUNT_PUBLIC_KEY").map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let market = s.market.xlm_usdc().await.map_err(|error| {
        tracing::warn!(%error, "intent validation market snapshot failed");
        StatusCode::BAD_GATEWAY
    })?;
    let mid = market.mid_price.ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let mut validation =
        validate_intent(&intent, &expected_source, mid, now, &RiskPolicy::default());
    if s.kill_switch_active {
        validation.valid_for_signer_review = false;
        validation.violations.push("global_kill_switch_active");
    }
    let store = s.store.clone();
    let evidence_ids = intent.evidence_ids.clone();
    let evidence_ok = tokio::task::spawn_blocking(move || {
        store.evidence_bundle_is_fresh(&evidence_ids, now, 120_000)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "intent evidence reference check failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    if !evidence_ok {
        validation.valid_for_signer_review = false;
        validation
            .violations
            .push("missing_stale_or_incomplete_evidence_bundle");
    }
    let source_key = intent.intent_id.clone();
    let payload = json!({
        "intent":intent,"validation":validation,"signer_status":"not_implemented",
        "can_sign":false,"can_submit":false,
        "warning":"A valid intent is only eligible for future signer review; this endpoint never signs or submits transactions."
    });
    let store = s.store.clone();
    let saved = payload.clone();
    let inserted = tokio::task::spawn_blocking(move || {
        store.record_evidence_once(
            "transaction.intent_validation",
            "vesper_transaction_policy",
            &source_key,
            Some(now),
            now,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "intent validation evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    if !inserted {
        return Err(StatusCode::CONFLICT);
    }
    Ok(Json(payload))
}

async fn portfolio_observe(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let account_id =
        env::var("STELLAR_ACCOUNT_PUBLIC_KEY").map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let account = s
        .market
        .account_snapshot(&account_id)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Portfolio account observation failed");
            StatusCode::BAD_GATEWAY
        })?;
    let market = s.market.xlm_usdc().await.map_err(|error| {
        tracing::warn!(%error, "Portfolio market price retrieval failed");
        StatusCode::BAD_GATEWAY
    })?;
    let mid = market.mid_price.ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let mut xlm_balance = 0.0_f64;
    let mut xlm_selling_liabilities = 0.0_f64;
    let mut usdc_balance = 0.0_f64;
    let mut usdc_selling_liabilities = 0.0_f64;
    let mut unpriced_assets = Vec::new();
    for balance in &account.balances {
        let amount = balance
            .balance
            .parse::<f64>()
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        let selling = balance
            .selling_liabilities
            .parse::<f64>()
            .map_err(|_| StatusCode::BAD_GATEWAY)?;
        if balance.asset_type == "native" {
            xlm_balance += amount;
            xlm_selling_liabilities += selling;
        } else if balance.asset_code.as_deref() == Some("USDC")
            && balance.asset_issuer.as_deref() == Some(USDC_ISSUER)
        {
            usdc_balance += amount;
            usdc_selling_liabilities += selling;
        } else if amount > 0.0 {
            unpriced_assets.push(json!({"asset_type":balance.asset_type,"asset_code":balance.asset_code,"asset_issuer":balance.asset_issuer,"balance":balance.balance}));
        }
    }
    let xlm_value = xlm_balance * mid;
    let usdc_value = usdc_balance;
    let valued_total = xlm_value + usdc_value;
    if !xlm_value.is_finite() || !valued_total.is_finite() {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let valuation_coverage = if unpriced_assets.is_empty() {
        "complete_for_returned_account_balances_only"
    } else {
        "partial"
    };
    let xlm_weight_pct = if valued_total > 0.0 {
        xlm_value / valued_total * 100.0
    } else {
        0.0
    };
    let mut warnings = Vec::new();
    if !unpriced_assets.is_empty() {
        warnings.push("Portfolio valuation is partial because non-XLM/USDC assets are not priced.");
    }
    if xlm_weight_pct >= 80.0 {
        warnings.push("XLM concentration is at least 80 percent of the valued subset.");
    }
    warnings.push("XLM unencumbered balance estimate does not subtract the required native reserve; do not treat it as spendable balance.");
    warnings.push("Valuation excludes claimable balances, liquidity-pool positions, Soroban positions, and off-chain holdings.");
    let retrieved_at = account.retrieved_at_unix_ms as i64;
    let portfolio = json!({
        "schema_version":"1.0","account_id":account.account_id,"network":"stellar-mainnet",
        "valuation_pair":"XLM/USDC","mid_price_usdc_per_xlm":mid,
        "xlm_balance":xlm_balance,"xlm_selling_liabilities":xlm_selling_liabilities,
        "xlm_unencumbered_before_reserve":(xlm_balance-xlm_selling_liabilities).max(0.0),
        "xlm_value_usdc":xlm_value,"usdc_balance":usdc_balance,
        "usdc_selling_liabilities":usdc_selling_liabilities,
        "usdc_unencumbered":(usdc_balance-usdc_selling_liabilities).max(0.0),
        "valued_subset_total_usdc":valued_total,"xlm_weight_pct_of_valued_subset":xlm_weight_pct,
        "unpriced_assets":unpriced_assets,"valuation_coverage":valuation_coverage,
        "market_ledger":market.latest_ledger,"account_ledger":account.last_modified_ledger,
        "retrieved_at_unix_ms":retrieved_at,"warnings":warnings,"authority":"read_only_no_signing"
    });
    let source_key = format!("{}:{}", account_id, retrieved_at);
    let store = s.store.clone();
    let saved = portfolio.clone();
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "portfolio.observation",
            "vesper_portfolio_observer",
            &source_key,
            Some(retrieved_at),
            retrieved_at,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "portfolio evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(portfolio))
}

async fn wallet_observe(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let account_id =
        env::var("STELLAR_ACCOUNT_PUBLIC_KEY").map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let snapshot = s
        .market
        .account_snapshot(&account_id)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Stellar public account observation failed");
            StatusCode::BAD_GATEWAY
        })?;
    let payload = serde_json::to_value(&snapshot).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let store = s.store.clone();
    let saved = payload.clone();
    let key = snapshot.account_id.clone();
    let event_time = snapshot.retrieved_at_unix_ms as i64;
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "stellar.account_snapshot",
            "stellar_horizon_account",
            &key,
            Some(event_time),
            event_time,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "wallet observation evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(
        json!({"account":payload,"authority":"public_read_only_no_signing"}),
    ))
}

async fn risk_policy(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let policy = RiskPolicy::default();
    let value = serde_json::to_value(policy).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(
        json!({"policy":value,"status":"provisional_engineering_defaults","live_execution":"disabled","kill_switch_active":s.kill_switch_active}),
    ))
}

async fn risk_evaluate(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Json(input): Json<RiskInput>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let mut input = input;
    input.kill_switch_active |= s.kill_switch_active;
    let decision = RiskPolicy::default()
        .evaluate(&input)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(Json(json!({
        "decision":decision,
        "input_provenance":"caller_supplied_hypothetical_values",
        "warning":"This endpoint is not a transaction authorization or live pre-trade approval."
    })))
}

async fn walk_forward_backtest(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<BacktestQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let resolution = CandleResolution::parse(q.resolution.as_deref().unwrap_or("1h"))
        .ok_or(StatusCode::BAD_REQUEST)?;
    let lookback = q.lookback.unwrap_or(500);
    if !(30..=2000).contains(&lookback) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let candles =
        tokio::task::spawn_blocking(move || store.latest_candles(resolution.millis, lookback))
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
            .map_err(|error| {
                tracing::error!(%error, "walk-forward candle query failed");
                StatusCode::SERVICE_UNAVAILABLE
            })?;
    let report = strategy::walk_forward_validate(&candles, 3, 10_000.0, 0.10, 10.0, 5.0)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let gate = risk::assess_walk_forward(&report);
    let source_key = format!(
        "XLM/USDC:{}:{}:{}",
        resolution.millis,
        report
            .folds
            .first()
            .map(|f| f.evaluation_start_ms)
            .unwrap_or(0),
        report
            .folds
            .last()
            .map(|f| f.evaluation_end_ms)
            .unwrap_or(0)
    );
    let payload = json!({"report":report,"risk_gate":gate,"execution_authority":"none","mode":"walk_forward_simulation_only"});
    let as_of = candles.last().map(|c| c.bucket_start_ms);
    let store = s.store.clone();
    let saved = payload.clone();
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "strategy.walk_forward",
            "vesper_walk_forward_engine",
            &source_key,
            as_of,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "walk-forward evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(payload))
}

async fn paper_backtest(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<BacktestQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let resolution = CandleResolution::parse(q.resolution.as_deref().unwrap_or("1h"))
        .ok_or(StatusCode::BAD_REQUEST)?;
    let lookback = q.lookback.unwrap_or(500);
    if !(21..=2000).contains(&lookback) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let candles =
        tokio::task::spawn_blocking(move || store.latest_candles(resolution.millis, lookback))
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
            .map_err(|error| {
                tracing::error!(%error, "paper backtest candle query failed");
                StatusCode::SERVICE_UNAVAILABLE
            })?;
    let report = strategy::sma_cross_backtest(&candles, 10_000.0, 0.10, 10.0, 5.0)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let report_payload =
        serde_json::to_value(&report).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let risk_gate = risk::assess_paper_strategy(&report);
    let payload = json!({"report":report_payload,"risk_gate":risk_gate,"execution_authority":"none","mode":"paper_only"});
    let as_of = candles.last().map(|c| c.bucket_start_ms);
    let source_key = format!(
        "{}:{}:{}:{}",
        report.pair,
        report.resolution_ms,
        report.strategy_version,
        as_of.unwrap_or(0)
    );
    let store = s.store.clone();
    let saved = payload.clone();
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "strategy.paper_backtest",
            "vesper_paper_engine",
            &source_key,
            as_of,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "paper backtest evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(payload))
}

async fn market_analysis(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let mut timeframes = Vec::new();
    let mut returns = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut latest_bucket = 0_i64;
    for name in ["1h", "1d", "1w"] {
        let resolution = CandleResolution::parse(name).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
        let store = s.store.clone();
        let candles =
            tokio::task::spawn_blocking(move || store.latest_candles(resolution.millis, 24))
                .await
                .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
                .map_err(|error| {
                    tracing::error!(%error, "analysis candle query failed");
                    StatusCode::SERVICE_UNAVAILABLE
                })?;
        match MarketFeatures::derive(&candles, resolution, now) {
            Ok(features) => {
                latest_bucket = latest_bucket.max(features.last_bucket_ms);
                if features.freshness_age_ms > 2 * resolution.millis {
                    warnings.push(format!(
                        "{} data is stale relative to two candle intervals",
                        name
                    ));
                }
                if features.max_drawdown_pct >= 5.0 {
                    warnings.push(format!(
                        "{} window contains a drawdown of at least 5 percent",
                        name
                    ));
                }
                returns.push(features.cumulative_return_pct);
                timeframes
                    .push(json!({"resolution":name,"status":"available","features":features}));
            }
            Err(_) => timeframes.push(json!({"resolution":name,"status":"insufficient_history"})),
        }
    }
    let alignment = if returns.len() != 3 {
        "insufficient_multi_timeframe_history"
    } else if returns.iter().all(|v| *v > 0.5) {
        "positive_alignment"
    } else if returns.iter().all(|v| *v < -0.5) {
        "negative_alignment"
    } else {
        "mixed_alignment"
    };
    if warnings.is_empty() {
        warnings.push("No configured data-quality or drawdown warning was triggered; this is not evidence of low risk.".into());
    }
    let analysis = json!({
        "schema_version":"1.0","pair":"XLM/USDC","network":"stellar-mainnet",
        "as_of_unix_ms":now,"analysis_type":"deterministic_multi_timeframe_market_structure",
        "timeframes":timeframes,"alignment":alignment,"warnings":warnings,
        "decision_authority":"observe_only","trade_signal":null,
        "limitations":[
            "Uses only stored Stellar-native XLM/USDC trade aggregations, not cross-venue prices.",
            "Missing trade intervals are not synthesized; incomplete history yields insufficient status.",
            "No news, social sentiment, macro data, or wallet flows are included.",
            "Alignment is descriptive and is not a forecast or investment recommendation."
        ]
    });
    let store = s.store.clone();
    let payload = analysis.clone();
    let source_key = format!("XLM/USDC:multi_tf:{}", latest_bucket);
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "market.analysis",
            "vesper_deterministic_analysis",
            &source_key,
            if latest_bucket > 0 {
                Some(latest_bucket)
            } else {
                None
            },
            now,
            &payload,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "analysis evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(analysis))
}

async fn market_features(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<FeatureQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let resolution_name = q.resolution.as_deref().unwrap_or("1h");
    let resolution = CandleResolution::parse(resolution_name).ok_or(StatusCode::BAD_REQUEST)?;
    let lookback = q.lookback.unwrap_or(24);
    if !(2..=2000).contains(&lookback) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let candles =
        tokio::task::spawn_blocking(move || store.latest_candles(resolution.millis, lookback))
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
            .map_err(|error| {
                tracing::error!(%error, "feature candle query failed");
                StatusCode::SERVICE_UNAVAILABLE
            })?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let features = MarketFeatures::derive(&candles, resolution, now)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let payload = serde_json::to_value(&features).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let source_key = format!(
        "{}:{}:{}",
        features.pair, features.resolution, features.last_bucket_ms
    );
    let store = s.store.clone();
    let saved = payload.clone();
    tokio::task::spawn_blocking(move || {
        store.record_evidence(
            "market.features",
            "vesper_feature_engine",
            &source_key,
            Some(features.last_bucket_ms),
            now,
            &saved,
        )
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "derived feature persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(
        json!({"features":payload,"evidence_source":"vesper_feature_engine","authority":"read_only"}),
    ))
}

async fn evidence(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<EvidenceQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    if !(1..=200).contains(&q.limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let rows = tokio::task::spawn_blocking(move || store.recent_evidence(q.limit))
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "evidence query failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    let returned = rows.len();
    let store = s.store.clone();
    let count = tokio::task::spawn_blocking(move || store.evidence_count())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "evidence count failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    Ok(Json(
        json!({"evidence":rows,"returned":returned,"total":count,"limit":q.limit}),
    ))
}

async fn scan_stellar_liquidity_pools(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<AssetScanQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let limit = q.limit.unwrap_or(200);
    if !(1..=200).contains(&limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let cursor = tokio::task::spawn_blocking(move || store.liquidity_pool_scan_cursor())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "liquidity pool cursor query failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    let page = s
        .market
        .liquidity_pool_page(cursor.as_deref(), limit)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Stellar liquidity pool page retrieval failed");
            StatusCode::BAD_GATEWAY
        })?;
    let scanned_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let store = s.store.clone();
    let pools = page.pools.clone();
    let next_cursor = page.next_cursor.clone();
    let persisted = tokio::task::spawn_blocking(move || {
        store.persist_liquidity_pool_page(&pools, next_cursor.as_deref(), page.has_more, scanned_at)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "liquidity pool evidence persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(json!({
        "stream":"stellar_liquidity_pools","received":page.pools.len(),"upserted":persisted,
        "has_more":page.has_more,"next_cursor":page.next_cursor,
        "next_action":"Call again to continue; after the last page, a later call starts a fresh catalogue pass.",
        "authority":"read_only"
    })))
}

async fn scan_stellar_operations(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<AssetScanQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let limit = q.limit.unwrap_or(200);
    if !(1..=200).contains(&limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let cursor = tokio::task::spawn_blocking(move || store.operation_scan_cursor())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "operations cursor query failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    let scanned_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    if cursor.is_none() {
        let latest = s
            .market
            .operations_page(None, "desc", 1)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "initial Stellar operations cursor retrieval failed");
                StatusCode::BAD_GATEWAY
            })?;
        let initial_cursor = latest.next_cursor.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let store = s.store.clone();
        let saved_cursor = initial_cursor.clone();
        tokio::task::spawn_blocking(move || {
            store.set_scan_cursor("operations", &saved_cursor, scanned_at)
        })
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "initial operations cursor persistence failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
        return Ok(Json(
            json!({"stream":"stellar_operations","initialized":true,"received":0,"cursor":initial_cursor,"next_action":"Call again to ingest newly closed-ledger operations.","authority":"read_only"}),
        ));
    }
    let page = s
        .market
        .operations_page(cursor.as_deref(), "asc", limit)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Stellar operations page retrieval failed");
            StatusCode::BAD_GATEWAY
        })?;
    let store = s.store.clone();
    let records = page.records.clone();
    let next_cursor = page.next_cursor.clone();
    let persisted = tokio::task::spawn_blocking(move || {
        store.persist_operation_page(&records, next_cursor.as_deref(), scanned_at)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "Stellar operations persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(json!({
        "stream":"stellar_operations","initialized":false,"received":page.records.len(),
        "upserted":persisted,"has_more":page.has_more,"cursor":page.next_cursor.or(cursor),
        "next_action":"Call again to continue from the durable cursor.","authority":"read_only"
    })))
}

async fn scan_stellar_assets(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<AssetScanQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    let limit = q.limit.unwrap_or(200);
    if !(1..=200).contains(&limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let cursor = tokio::task::spawn_blocking(move || store.asset_scan_cursor())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "asset scan cursor query failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    let page = s
        .market
        .asset_page(cursor.as_deref(), limit)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Stellar asset catalogue page retrieval failed");
            StatusCode::BAD_GATEWAY
        })?;
    let scanned_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let store = s.store.clone();
    let assets = page.assets.clone();
    let next_cursor = page.next_cursor.clone();
    let persisted = tokio::task::spawn_blocking(move || {
        store.persist_asset_page(&assets, next_cursor.as_deref(), page.has_more, scanned_at)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "Stellar asset page persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    let store = s.store.clone();
    let total = tokio::task::spawn_blocking(move || store.asset_count())
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "Stellar asset count failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    Ok(Json(json!({
        "stream":"stellar_assets","network":"mainnet","received":page.assets.len(),
        "upserted":persisted,"catalogue_total":total,"has_more":page.has_more,
        "next_cursor":page.next_cursor,
        "next_action":"Call this endpoint again to resume from the saved cursor.",
        "authority":"read_only"
    })))
}

async fn market_candles(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<CandleQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    if !(1..=2000).contains(&q.limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let resolution = CandleResolution::parse(&q.resolution).ok_or(StatusCode::BAD_REQUEST)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_millis() as i64;
    let requested_end = q.end_time.unwrap_or(now);
    if requested_end > now {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let end = requested_end.div_euclid(resolution.millis) * resolution.millis;
    let explicit_start = q.start_time;
    let store_for_checkpoint = s.store.clone();
    let watermark = tokio::task::spawn_blocking(move || {
        store_for_checkpoint.candle_watermark(resolution.millis)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "candle watermark query failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    let requested_start = explicit_start.unwrap_or_else(|| {
        watermark
            .map(|w| w.saturating_sub(2 * resolution.millis))
            .unwrap_or_else(|| end.saturating_sub(resolution.max_window_ms))
    });
    let start = requested_start.div_euclid(resolution.millis) * resolution.millis;
    if start < 0 || end <= start || end - start > resolution.max_window_ms {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let candles = s
        .market
        .trade_candles(resolution, start, end)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Stellar historical candle retrieval failed");
            StatusCode::BAD_GATEWAY
        })?;
    let retrieved_at = now;
    let store = s.store.clone();
    let persisted = candles.clone();
    let stored = tokio::task::spawn_blocking(move || {
        store.upsert_candles(&persisted, resolution.millis, end, retrieved_at)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "candle persistence failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    let store = s.store.clone();
    let rows = tokio::task::spawn_blocking(move || {
        store.recent_candles(resolution.millis, start, end, q.limit)
    })
    .await
    .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    .map_err(|error| {
        tracing::error!(%error, "candle query failed");
        StatusCode::SERVICE_UNAVAILABLE
    })?;
    Ok(Json(json!({
        "pair":"XLM/USDC","resolution":resolution.name,"resolution_ms":resolution.millis,
        "start_time":start,"end_time":end,"received":candles.len(),"upserted":stored,
        "returned":rows.len(),"watermark_end_time":end,"incremental_default":explicit_start.is_none(),"candles":rows,
        "limitations":["Only trade-bearing intervals are returned; missing intervals are not synthesized as zero-volume candles.","Public SDF Horizon history may be limited to approximately one year."]
    })))
}

async fn events(
    State(s): State<Arc<AppState>>,
    h: HeaderMap,
    Query(q): Query<EventQuery>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&h, s.token.as_deref())?;
    if !(1..=100).contains(&q.limit) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let store = s.store.clone();
    let rows = tokio::task::spawn_blocking(move || store.recent(q.limit))
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
        .map_err(|error| {
            tracing::error!(%error, "event query failed");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    Ok(Json(json!({"events":rows,"limit":q.limit})))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .init();
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse::<u16>()?;
    let data_dir = env::var("VESPER_DATA_DIR").unwrap_or_else(|_| "/data".into());
    std::fs::create_dir_all(&data_dir)?;
    let database_path = std::path::PathBuf::from(data_dir).join("vesper.sqlite3");
    let store = EventStore::new(database_path.clone());
    store.initialize()?;
    let skills = SkillEngine::new(database_path.clone())?;
    let agent = AgentEngine::new(database_path.clone())?;
    let discovery = Discovery::new(
        database_path.clone(),
        env::var("VESPER_SKILL_REPOSITORY").unwrap_or_else(|_| "rameshyadavkaviti/agent-vesper".into()),
        env::var("VESPER_SKILL_BRANCH").unwrap_or_else(|_| "main".into()),
    )?;
    let poller=discovery.clone();
    tokio::spawn(async move { let mut ticks=tokio::time::interval(std::time::Duration::from_secs(300)); loop { ticks.tick().await; if let Err(error)=poller.sync().await { tracing::warn!(%error,"GitHub Skill discovery retry scheduled"); } } });
    let cognition = CognitionEngine::new(database_path)?;
    let network = env::var("STELLAR_NETWORK").unwrap_or_else(|_| "mainnet".into());
    if !network.eq_ignore_ascii_case("mainnet") {
        return Err(format!(
            "Unsupported STELLAR_NETWORK={network}; this runtime is configured for mainnet only"
        )
        .into());
    }
    let horizon_url = env::var("STELLAR_HORIZON_URL")
        .or_else(|_| env::var("VESPER_HORIZON_URL"))
        .unwrap_or_else(|_| "https://horizon.stellar.org".into());
    let market = MarketClient::new(horizon_url)?;
    let kill_switch_active = parse_kill_switch(env::var("VESPER_KILL_SWITCH").ok().as_deref());
    let token = env::var("VESPER_API_TOKEN")
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
    let signer = SignerClient::new(std::path::PathBuf::from(
        env::var("VESPER_SIGNER_SOCKET")
            .unwrap_or_else(|_| "/run/vesper-signer/signer.sock".into()),
    ));
    let state = Arc::new(AppState {
        token,
        service: env::var("VESPER_SERVICE_NAME").unwrap_or_else(|_| "VESPER".into()),
        store,
        market,
        kill_switch_active,
        signer,
        skills,
        discovery,
        cognition,
        agent,
        started: Instant::now(),
    });
    let agent_worker=state.clone();
    tokio::spawn(async move {
        let mut ticks=tokio::time::interval(std::time::Duration::from_secs(300));
        loop {
            ticks.tick().await;
            match run_shadow_cycle(agent_worker.clone()).await {
                Ok(result)=>tracing::info!(decision=%result["action"],"shadow agent cycle completed"),
                Err(error)=>tracing::warn!(%error,"shadow agent cycle failed; retrying next interval"),
            }
        }
    });
    let app = Router::new()
        .route("/", get(root))
        .route("/panel", get(panel))
        .route("/health", get(health))
        .route("/v1/identity", get(identity))
        .route("/v1/status", get(status))
        .route("/v1/capabilities", get(capabilities))
        .route("/v1/market/xlm-usdc", get(market_xlm_usdc))
        .route("/v1/market/xlm-usdc/candles", get(market_candles))
        .route("/v1/stellar/assets/scan", get(scan_stellar_assets))
        .route("/v1/stellar/operations/scan", get(scan_stellar_operations))
        .route(
            "/v1/stellar/liquidity-pools/scan",
            get(scan_stellar_liquidity_pools),
        )
        .route("/v1/evidence", get(evidence))
        .route("/v1/market/xlm-usdc/features", get(market_features))
        .route("/v1/market/xlm-usdc/analysis", get(market_analysis))
        .route("/v1/strategies/paper-backtest", get(paper_backtest))
        .route("/v1/strategies/walk-forward", get(walk_forward_backtest))
        .route("/v1/wallet/observe", get(wallet_observe))
        .route("/v1/portfolio/observe", get(portfolio_observe))
        .route(
            "/v1/transactions/intent/validate",
            post(validate_transaction_intent),
        )
        .route("/v1/skills", get(skills_list).post(skills_register))
        .route("/v1/skills/discovery", get(discovery_status).post(discovery_sync))
        .route("/v1/skills/enable", post(skills_enable))
        .route("/v1/skills/execute", post(skills_execute))
        .route("/v1/cognition/knowledge", post(cognition_knowledge_ingest))
        .route("/v1/cognition/recall", post(cognition_recall))
        .route("/v1/cognition/experiences", post(cognition_record_experience))
        .route("/v1/cognition/metrics", get(cognition_metrics))
        .route("/v1/agent/status", get(agent_status))
        .route("/v1/agent/decisions", get(agent_decisions))
        .route("/v1/agent/cycle", post(agent_cycle))
        .route("/v1/agent/control", post(agent_control))
        .route("/v1/signer/status", get(signer_status))
        .route("/v1/transactions/sign", post(sign_transaction))
        .route("/v1/risk/policy", get(risk_policy))
        .route("/v1/risk/evaluate", post(risk_evaluate))
        .route("/v1/events", post(create_event).get(events))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!(port, "VESPER Rust runtime listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_token_fails_closed() {
        assert_eq!(
            authorize(&HeaderMap::new(), None),
            Err(StatusCode::SERVICE_UNAVAILABLE)
        );
    }
    #[test]
    fn bearer_token_is_checked() {
        let mut h = HeaderMap::new();
        h.insert(header::AUTHORIZATION, "Bearer secret".parse().unwrap());
        assert_eq!(authorize(&h, Some("secret")), Ok(()));
        assert_eq!(authorize(&h, Some("other")), Err(StatusCode::UNAUTHORIZED));
    }
    #[test]
    fn invalid_event_outcome_is_rejected() {
        let e = NewEvent {
            event_type: "trade".into(),
            summary: "x".into(),
            source: "test".into(),
            outcome: "maybe".into(),
        };
        assert!(!valid_event(&e));
    }
    #[test]
    fn global_kill_switch_defaults_to_active_and_requires_explicit_false() {
        assert!(parse_kill_switch(None));
        assert!(parse_kill_switch(Some("true")));
        assert!(parse_kill_switch(Some("0")));
        assert!(!parse_kill_switch(Some("false")));
        assert!(!parse_kill_switch(Some("FALSE")));
    }
}
