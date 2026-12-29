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
use path_discovery::{generate_paths, rank_assets};
use serde_json::json;
use std::{env, path::PathBuf, time::Duration};
use store::EventStore;
use tokio::task::JoinSet;

fn now_ms() -> Result<i64, Box<dyn std::error::Error>> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let horizon = env::var("STELLAR_HORIZON_URL")
        .unwrap_or_else(|_| "https://horizon.stellar.org".to_owned());
    let data_dir = PathBuf::from(
        env::var("VESPER_ARBITRAGE_WORKER_DATA_DIR").unwrap_or_else(|_| "/data/arbitrage-worker".into()),
    );
    std::fs::create_dir_all(&data_dir)?;
    let store = EventStore::new(data_dir.join("worker.sqlite3"));
    store.initialize()?;
    let market = MarketClient::new(horizon.clone()).map_err(std::io::Error::other)?;
    let quotes = LiveQuoteCollector::new(horizon).map_err(std::io::Error::other)?;
    let page_size = env::var("VESPER_ARBITRAGE_PAGE_SIZE")
        .ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(100).clamp(10, 200);
    let path_batch = env::var("VESPER_ARBITRAGE_PATH_BATCH")
        .ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(50).clamp(1, 50);
    let input_usdc = env::var("VESPER_ARBITRAGE_INPUT_USDC")
        .ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(25.0);
    if !input_usdc.is_finite() || !(0.0..=100.0).contains(&input_usdc) || input_usdc == 0.0 {
        return Err("VESPER_ARBITRAGE_INPUT_USDC must be >0 and <=100".into());
    }
    let pause_ms = env::var("VESPER_ARBITRAGE_PAGE_PAUSE_MS")
        .ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(1_000).clamp(250, 60_000);
    let cycle_pause = env::var("VESPER_ARBITRAGE_RESCAN_PAUSE_SECS")
        .ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(900).clamp(60, 86_400);
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .init();

    loop {
        let mut cursor = store.asset_scan_cursor()?;
        let mut page_number = 0_u64;
        let mut total_assets = 0_u64;
        let mut attempted = 0_u64;
        let mut completed = 0_u64;
        loop {
            let page = market.asset_page(cursor.as_deref(), page_size).await
                .map_err(std::io::Error::other)?;
            if page.assets.is_empty() {
                if page.has_more {
                    return Err("Horizon returned an empty page while advertising more assets".into());
                }
                store.persist_asset_page(&[], None, false, now_ms()?)?;
                break;
            }
            let next_cursor = page.next_cursor.clone();
            let has_more = page.has_more;
            let ranked = rank_assets(page.assets.clone());
            let paths = generate_paths(&ranked, path_batch);
            let page_assets = page.assets.len();
            store.persist_asset_page(&page.assets, next_cursor.as_deref(), has_more, now_ms()?)?;
            total_assets += page_assets as u64;
            page_number += 1;

            let mut tasks = JoinSet::new();
            let mut pending = paths.into_iter();
            while tasks.len() < 2 {
                let Some(path) = pending.next() else { break };
                let collector = quotes.clone();
                tasks.spawn(async move {
                    let result = collector.triangular_cycle(&path.asset_a, &path.asset_b, input_usdc).await;
                    (path, result)
                });
            }
            loop {
                let Some(joined) = tasks.join_next().await else { break };
                match joined {
                    Ok((path, Ok(quote))) if quote.complete && quote.ledger_consistency => {
                        let fee = env::var("VESPER_ARBITRAGE_NETWORK_FEE_USDC")
                            .ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.01);
                        if !fee.is_finite() || !(0.0..=1.0).contains(&fee) {
                            return Err("invalid VESPER_ARBITRAGE_NETWORK_FEE_USDC".into());
                        }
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
                            leg1_fee_bps: 0.0, leg2_fee_bps: 0.0, leg3_fee_bps: 0.0,
                            slippage_buffer_bps: 10.0,
                            estimated_network_fee_usdc: fee,
                            quoted_at_ms: quote.quoted_at_ms,
                            source: quote.source.into(),
                        };
                        let evaluation = arbitrage::evaluate_cycle(&cycle, quote.quoted_at_ms)
                            .map_err(std::io::Error::other)?;
                        let payload = json!({"path":path,"quote":quote,"evaluation":evaluation});
                        let key = format!("{}:{}", cycle.cycle_id, cycle.quoted_at_ms);
                        store.record_evidence(
                            "arbitrage.discovery_candidate", "stellar_horizon_background_worker",
                            &key, Some(cycle.quoted_at_ms), cycle.quoted_at_ms, &payload,
                        )?;
                        completed += 1;
                    }
                    Ok((_path, Ok(_))) => tracing::debug!("quote rejected: incomplete depth or ledger mismatch"),
                    Ok((_path, Err(error))) => tracing::debug!(%error, "path quote rejected"),
                    Err(error) => tracing::warn!(%error, "quote task failed"),
                }
                attempted += 1;
                if let Some(path) = pending.next() {
                    let collector = quotes.clone();
                    tasks.spawn(async move {
                        let result = collector.triangular_cycle(&path.asset_a, &path.asset_b, input_usdc).await;
                        (path, result)
                    });
                }
            }
            tracing::info!(page_number, page_assets, ranked_assets=ranked.len(), page_paths=attempted, completed_quotes=completed, "Stellar arbitrage catalogue page scanned");
            cursor = next_cursor;
            if !has_more { break; }
            tokio::time::sleep(Duration::from_millis(pause_ms)).await;
        }
        let summary = json!({
            "network":"stellar-mainnet","mode":"paper_only","catalogue_pages":page_number,
            "assets_seen":total_assets,"paths_attempted":attempted,"quotes_completed":completed,
            "scan_completed_at_ms":now_ms()?,"coverage_note":"All Horizon asset pages were traversed. Path quotes are bounded to the configured first path batch per page; this is not yet exhaustive pairwise coverage across the complete asset universe.",
            "authority":"read_only_no_signing_no_submission"
        });
        store.record_evidence(
            "arbitrage.worker_scan", "stellar_horizon_background_worker",
            &format!("scan:{}", summary["scan_completed_at_ms"]), Some(now_ms()?), now_ms()?, &summary,
        )?;
        tracing::info!(pages=page_number, assets=total_assets, attempted, completed, "Stellar asset catalogue scan completed");
        tokio::time::sleep(Duration::from_secs(cycle_pause)).await;
    }
}
