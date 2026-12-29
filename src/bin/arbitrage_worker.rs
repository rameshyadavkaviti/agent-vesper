#![allow(dead_code)] // Shared runtime modules expose APIs not used by this standalone worker.

#[path = "../arbitrage.rs"]
mod arbitrage;
#[path = "../live_quotes.rs"]
mod live_quotes;
#[path = "../market.rs"]
mod market;
#[path = "../path_discovery.rs"]
mod path_discovery;
#[path = "../store.rs"]
mod store;

use live_quotes::LiveQuoteCollector;
use market::MarketClient;
use path_discovery::{TriangularPath, rank_assets};
use serde_json::json;
use std::{env, path::PathBuf, time::Duration};
use store::EventStore;
use tokio::task::JoinSet;

fn now_ms() -> Result<i64, Box<dyn std::error::Error>> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64)
}

fn path_at(assets: &[live_quotes::AssetInput], index: u64) -> TriangularPath {
    let n = assets.len() as u64;
    let i = index / (n - 1);
    let mut j = index % (n - 1);
    if j >= i {
        j += 1;
    }
    let a = assets[i as usize].clone();
    let b = assets[j as usize].clone();
    let label = |asset: &live_quotes::AssetInput| {
        format!(
            "{}:{}",
            asset.code.as_deref().unwrap_or("XLM"),
            asset.issuer.as_deref().unwrap_or("native")
        )
    };
    TriangularPath {
        path_id: format!("USDC>{}>{}>USDC", label(&a), label(&b)),
        asset_a: a,
        asset_b: b,
    }
}

async fn evaluate_batch(
    store: &EventStore,
    collector: &LiveQuoteCollector,
    paths: Vec<TriangularPath>,
    input_usdc: f64,
    network_fee: f64,
) -> Result<(u64, u64), Box<dyn std::error::Error>> {
    let mut tasks = JoinSet::new();
    let mut pending = paths.into_iter();
    let mut attempted = 0_u64;
    let mut completed = 0_u64;
    while tasks.len() < 2 {
        let Some(path) = pending.next() else { break };
        let quotes = collector.clone();
        tasks.spawn(async move {
            let result = quotes
                .triangular_cycle(&path.asset_a, &path.asset_b, input_usdc)
                .await;
            (path, result)
        });
    }
    while let Some(joined) = tasks.join_next().await {
        attempted += 1;
        let (path, result) = joined?;
        let (payload, event_time) = match result {
            Ok(quote) if quote.complete && quote.ledger_consistency => {
                let cycle = arbitrage::CycleQuote {
                    cycle_id: quote.cycle_id.clone(),
                    asset_a: quote.leg1.buying_asset.clone(),
                    asset_b: quote.leg2.buying_asset.clone(),
                    asset_c: "USDC".into(),
                    input_usdc: quote.input_usdc,
                    leg1_output: quote.leg1.output_amount,
                    leg2_input: quote.leg1.output_amount,
                    leg2_output: quote.leg2.output_amount,
                    leg3_input: quote.leg2.output_amount,
                    leg3_output_usdc: quote.output_usdc,
                    leg1_fee_bps: 0.0,
                    leg2_fee_bps: 0.0,
                    leg3_fee_bps: 0.0,
                    slippage_buffer_bps: 10.0,
                    estimated_network_fee_usdc: network_fee,
                    quoted_at_ms: quote.quoted_at_ms,
                    source: quote.source.into(),
                };
                let evaluation =
                    arbitrage::evaluate_cycle(&cycle, now_ms()?).map_err(std::io::Error::other)?;
                completed += 1;
                (
                    json!({"path":path.clone(),"quote":quote,"evaluation":evaluation}),
                    cycle.quoted_at_ms,
                )
            }
            Ok(quote) => (
                json!({"path":path.clone(),"rejection":"incomplete_depth_or_ledger_mismatch","quote":quote}),
                now_ms()?,
            ),
            Err(error) => (
                json!({"path":path.clone(),"rejection":"quote_collection_failed","detail":error}),
                now_ms()?,
            ),
        };
        let key = path.path_id.clone();
        store.record_evidence(
            "arbitrage.discovery_path",
            "stellar_horizon_global_pair_worker",
            &key,
            Some(event_time),
            now_ms()?,
            &payload,
        )?;
        if let Some(path) = pending.next() {
            let quotes = collector.clone();
            tasks.spawn(async move {
                let result = quotes
                    .triangular_cycle(&path.asset_a, &path.asset_b, input_usdc)
                    .await;
                (path, result)
            });
        }
    }
    Ok((attempted, completed))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let horizon = env::var("STELLAR_HORIZON_URL")
        .unwrap_or_else(|_| "https://horizon.stellar.org".to_owned());
    let data_dir = PathBuf::from(
        env::var("VESPER_ARBITRAGE_WORKER_DATA_DIR")
            .unwrap_or_else(|_| "/data/arbitrage-worker".into()),
    );
    std::fs::create_dir_all(&data_dir)?;
    let store = EventStore::new(data_dir.join("worker.sqlite3"));
    store.initialize()?;
    let market = MarketClient::new(horizon.clone()).map_err(std::io::Error::other)?;
    let quotes = LiveQuoteCollector::new(horizon).map_err(std::io::Error::other)?;
    let page_size = env::var("VESPER_ARBITRAGE_PAGE_SIZE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(100)
        .clamp(10, 200);
    let path_batch = env::var("VESPER_ARBITRAGE_PATH_BATCH")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(50)
        .clamp(1, 50);
    let input_usdc = env::var("VESPER_ARBITRAGE_INPUT_USDC")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(25.0);
    if !input_usdc.is_finite() || !(0.0..=100.0).contains(&input_usdc) || input_usdc == 0.0 {
        return Err("VESPER_ARBITRAGE_INPUT_USDC must be >0 and <=100".into());
    }
    let network_fee = env::var("VESPER_ARBITRAGE_NETWORK_FEE_USDC")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.01);
    if !network_fee.is_finite() || !(0.0..=1.0).contains(&network_fee) {
        return Err("VESPER_ARBITRAGE_NETWORK_FEE_USDC must be between 0 and 1".into());
    }
    let page_pause_ms = env::var("VESPER_ARBITRAGE_PAGE_PAUSE_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1_000)
        .clamp(250, 60_000);
    let pair_pause_ms = env::var("VESPER_ARBITRAGE_PAIR_PAUSE_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(500)
        .clamp(100, 60_000);
    let cycle_pause = env::var("VESPER_ARBITRAGE_RESCAN_PAUSE_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(900)
        .clamp(60, 86_400);
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .init();

    loop {
        // Resume an in-progress pair scan against its frozen persisted catalogue.
        // Otherwise finish/resume asset pagination, clearing stale rows only for a new scan.
        let pair_resume = store.scan_cursor("arbitrage_pairs")?;
        let mut page_number = 0_u64;
        let mut total_assets = 0_u64;
        if pair_resume.is_none() {
            let mut cursor = store.asset_scan_cursor()?;
            if cursor.is_none() {
                store.clear_asset_catalogue()?;
            }
            loop {
                let page = market
                    .asset_page(cursor.as_deref(), page_size)
                    .await
                    .map_err(std::io::Error::other)?;
                if page.assets.is_empty() {
                    if page.has_more {
                        return Err(
                            "Horizon returned an empty asset page while advertising more pages"
                                .into(),
                        );
                    }
                    store.persist_asset_page(&[], None, false, now_ms()?)?;
                    break;
                }
                let next_cursor = page.next_cursor.clone();
                let has_more = page.has_more;
                let count = page.assets.len() as u64;
                store.persist_asset_page(
                    &page.assets,
                    next_cursor.as_deref(),
                    has_more,
                    now_ms()?,
                )?;
                page_number += 1;
                total_assets += count;
                tracing::info!(
                    page_number,
                    count,
                    has_more,
                    "persisted Stellar asset catalogue page"
                );
                cursor = next_cursor;
                if !has_more {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(page_pause_ms)).await;
            }
        } else {
            total_assets = store.asset_count()?;
            tracing::info!(resume_cursor=%pair_resume.as_deref().unwrap_or("0"), total_assets, "resuming pair scan without mutating its asset catalogue");
        }

        // Phase 2: build the complete globally ordered directed pair universe.
        let stored = store.tradable_assets()?;
        let assets = rank_assets(stored);
        let n = assets.len() as u64;
        let total_pairs = n.saturating_mul(n.saturating_sub(1));
        let mut offset = store
            .scan_cursor("arbitrage_pairs")?
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(0);
        if offset > total_pairs {
            offset = 0;
        }
        let mut attempted = 0_u64;
        let mut completed = 0_u64;
        tracing::info!(
            catalogue_pages = page_number,
            total_assets,
            tradable_assets = n,
            total_directed_paths = total_pairs,
            resume_offset = offset,
            "starting exhaustive directed triangular path scan"
        );

        while offset < total_pairs {
            let end = offset.saturating_add(path_batch).min(total_pairs);
            let paths = (offset..end).map(|index| path_at(&assets, index)).collect();
            let (batch_attempted, batch_completed) =
                evaluate_batch(&store, &quotes, paths, input_usdc, network_fee).await?;
            attempted += batch_attempted;
            completed += batch_completed;
            // Advance only after every path in this batch has a durable outcome record.
            offset = end;
            store.set_scan_cursor("arbitrage_pairs", &offset.to_string(), now_ms()?)?;
            tracing::info!(
                offset,
                total_pairs,
                batch_attempted,
                batch_completed,
                "global path batch checkpointed"
            );
            tokio::time::sleep(Duration::from_millis(pair_pause_ms)).await;
        }
        store.clear_scan_cursor("arbitrage_pairs")?;
        let finished_at = now_ms()?;
        let summary = json!({
            "network":"stellar-mainnet",
            "mode":"paper_only",
            "catalogue_pages":page_number,
            "catalogue_assets_received":total_assets,
            "tradable_assets":n,
            "directed_paths_total":total_pairs,
            "paths_attempted":attempted,
            "quotes_completed":completed,
            "scan_completed_at_ms":finished_at,
            "coverage":"all ordered pairs of distinct catalogued credit assets, evaluated as USDC>A>B>USDC",
            "limitations":["only assets with order-book liquidity can complete a quote","Horizon order-book snapshots must share a ledger","fee and slippage assumptions are estimates","no AMM pool routing or transaction execution simulation"],
            "authority":"read_only_no_signing_no_submission"
        });
        store.record_evidence(
            "arbitrage.worker_scan",
            "stellar_horizon_global_pair_worker",
            &format!("scan:{finished_at}"),
            Some(finished_at),
            finished_at,
            &summary,
        )?;
        tracing::info!(
            pages = page_number,
            assets = n,
            attempted,
            completed,
            "full directed path scan completed"
        );
        tokio::time::sleep(Duration::from_secs(cycle_pause)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_index_covers_every_directed_distinct_pair_once() {
        let assets = vec![
            live_quotes::AssetInput {
                code: Some("AAA".into()),
                issuer: Some("G111".into()),
            },
            live_quotes::AssetInput {
                code: Some("BBB".into()),
                issuer: Some("G222".into()),
            },
            live_quotes::AssetInput {
                code: Some("CCC".into()),
                issuer: Some("G333".into()),
            },
        ];
        let paths = (0..6)
            .map(|index| path_at(&assets, index))
            .collect::<Vec<_>>();
        let ids = paths
            .iter()
            .map(|path| path.path_id.clone())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(paths.len(), 6);
        assert_eq!(ids.len(), 6);
        assert!(
            paths
                .iter()
                .all(|path| path.asset_a.code != path.asset_b.code)
        );
        assert!(ids.contains("USDC>AAA:G111>BBB:G222>USDC"));
        assert!(ids.contains("USDC>BBB:G222>AAA:G111>USDC"));
        assert!(ids.contains("USDC>CCC:G333>BBB:G222>USDC"));
    }
}
