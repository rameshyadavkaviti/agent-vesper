//! Persistent shadow decision cycle. It observes and evaluates; it cannot sign or submit.
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde_json::Value;
use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct AgentEngine { path: PathBuf }

#[derive(Debug, Serialize)]
pub struct AgentDecision {
    pub id: i64,
    pub agent_id: &'static str,
    pub mode: &'static str,
    pub action: &'static str,
    pub rationale: String,
    pub created_at_ms: i64,
    pub strategy_version: &'static str,
    pub risk_policy_version: &'static str,
    pub market: Value,
    pub retrieved_context: Value,
    pub risk_checks: Vec<String>,
    pub submitted: bool,
}

#[derive(Debug, Serialize)]
pub struct AgentStatus {
    pub agent_id: &'static str,
    pub mode: &'static str,
    pub paused: bool,
    pub decisions_recorded: i64,
    pub latest_decision: Option<AgentDecision>,
    pub execution_authority: &'static str,
}

impl AgentEngine {
    pub fn new(path: PathBuf) -> Result<Self,String> {
        let engine=Self{path};let db=engine.connect()?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS agent_control(id INTEGER PRIMARY KEY CHECK(id=1),paused INTEGER NOT NULL DEFAULT 0); INSERT OR IGNORE INTO agent_control(id,paused) VALUES(1,0); CREATE TABLE IF NOT EXISTS agent_decisions(id INTEGER PRIMARY KEY AUTOINCREMENT,created_at_ms INTEGER NOT NULL,action TEXT NOT NULL,rationale TEXT NOT NULL,market_json TEXT NOT NULL,context_json TEXT NOT NULL,risk_json TEXT NOT NULL,submitted INTEGER NOT NULL DEFAULT 0,strategy_version TEXT NOT NULL,risk_policy_version TEXT NOT NULL); CREATE INDEX IF NOT EXISTS idx_agent_decisions_time ON agent_decisions(created_at_ms DESC);").map_err(|e|e.to_string())?;Ok(engine)
    }
    fn connect(&self)->Result<Connection,String>{let db=Connection::open(&self.path).map_err(|e|e.to_string())?;db.busy_timeout(Duration::from_secs(5)).map_err(|e|e.to_string())?;db.pragma_update(None,"journal_mode","WAL").map_err(|e|e.to_string())?;Ok(db)}
    pub fn paused(&self)->Result<bool,String>{self.connect()?.query_row("SELECT paused FROM agent_control WHERE id=1",[],|r|r.get(0)).map_err(|e|e.to_string())}
    pub fn set_paused(&self,paused:bool)->Result<(),String>{self.connect()?.execute("UPDATE agent_control SET paused=?1 WHERE id=1",[paused as i64]).map_err(|e|e.to_string())?;Ok(())}
    pub fn record_shadow_decision(&self,created_at_ms:i64,market:Value,context:Value,checks:Vec<String>)->Result<AgentDecision,String>{
        let market_status=market["status"].as_str().unwrap_or("unknown");
        let spread=market["spread_bps"].as_f64();
        let stale=market["stale"].as_bool().unwrap_or(true);
        let mut blockers=Vec::new();
        if market_status!="complete"{blockers.push("market_snapshot_incomplete".to_string())}
        if stale{blockers.push("market_data_stale_or_unverified".to_string())}
        if spread.is_none_or(|v|!v.is_finite()||v>100.0){blockers.push("spread_missing_or_over_policy_limit".to_string())}
        blockers.extend(checks);
        blockers.push("live_execution_disabled_by_policy".to_string());
        blockers.push("strategy_not_cleared_for_live_execution".to_string());
        let rationale=format!("Shadow cycle abstained. Blockers: {}",blockers.join(", "));
        let db=self.connect()?;
        db.execute("INSERT INTO agent_decisions(created_at_ms,action,rationale,market_json,context_json,risk_json,submitted,strategy_version,risk_policy_version) VALUES(?1,'abstain',?2,?3,?4,?5,0,'sma_crossover_long_only@0.1.0','0.1.0')",params![created_at_ms,rationale,market.to_string(),context.to_string(),serde_json::to_string(&blockers).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
        let id=db.last_insert_rowid();Ok(AgentDecision{id,agent_id:"vesper-shadow-agent-v1",mode:"shadow",action:"abstain",rationale,created_at_ms,strategy_version:"sma_crossover_long_only@0.1.0",risk_policy_version:"0.1.0",market,retrieved_context:context,risk_checks:blockers,submitted:false})
    }
    pub fn recent(&self,limit:usize)->Result<Vec<AgentDecision>,String>{let db=self.connect()?;let mut q=db.prepare("SELECT id,created_at_ms,rationale,market_json,context_json,risk_json FROM agent_decisions ORDER BY id DESC LIMIT ?1").map_err(|e|e.to_string())?;let rows=q.query_map([limit.clamp(1,100) as i64],|r|{let market:String=r.get(3)?;let context:String=r.get(4)?;let checks:String=r.get(5)?;Ok(AgentDecision{id:r.get(0)?,agent_id:"vesper-shadow-agent-v1",mode:"shadow",action:"abstain",rationale:r.get(2)?,created_at_ms:r.get(1)?,strategy_version:"sma_crossover_long_only@0.1.0",risk_policy_version:"0.1.0",market:serde_json::from_str(&market).unwrap_or(Value::Null),retrieved_context:serde_json::from_str(&context).unwrap_or(Value::Null),risk_checks:serde_json::from_str(&checks).unwrap_or_default(),submitted:false})}).map_err(|e|e.to_string())?;rows.collect::<Result<_,_>>().map_err(|e|e.to_string())}
    pub fn status(&self)->Result<AgentStatus,String>{let db=self.connect()?;let paused:bool=db.query_row("SELECT paused FROM agent_control WHERE id=1",[],|r|r.get(0)).map_err(|e|e.to_string())?;let count:i64=db.query_row("SELECT count(*) FROM agent_decisions",[],|r|r.get(0)).map_err(|e|e.to_string())?;let latest_id:Option<i64>=db.query_row("SELECT id FROM agent_decisions ORDER BY id DESC LIMIT 1",[],|r|r.get(0)).optional().map_err(|e|e.to_string())?;let latest=if let Some(id)=latest_id{self.recent(1)?.into_iter().find(|d|d.id==id)}else{None};Ok(AgentStatus{agent_id:"vesper-shadow-agent-v1",mode:"shadow",paused,decisions_recorded:count,latest_decision:latest,execution_authority:"observation and decision logging only; no signing or submission"})}
}

#[cfg(test)] mod tests {use super::*;#[test]fn shadow_cycle_is_persistent_and_always_abstains(){let dir=tempfile::tempdir().unwrap();let e=AgentEngine::new(dir.path().join("agent.db")).unwrap();let d=e.record_shadow_decision(1,serde_json::json!({"status":"complete","spread_bps":10.0,"stale":false}),serde_json::json!({"route":"deliberate_review"}),vec![]).unwrap();assert_eq!(d.action,"abstain");assert!(!d.submitted);assert!(d.risk_checks.contains(&"live_execution_disabled_by_policy".into()));let reopened=AgentEngine::new(dir.path().join("agent.db")).unwrap();let s=reopened.status().unwrap();assert_eq!(s.decisions_recorded,1);assert_eq!(s.latest_decision.unwrap().id,d.id);}#[test]fn pause_survives_restart(){let dir=tempfile::tempdir().unwrap();let path=dir.path().join("agent.db");let e=AgentEngine::new(path.clone()).unwrap();e.set_paused(true).unwrap();assert!(AgentEngine::new(path).unwrap().paused().unwrap());}}
