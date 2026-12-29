use crate::market::{Candle, StellarAsset, StellarLiquidityPool, StellarOperation};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct EventStore {
    path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct Event {
    pub id: i64,
    pub event_type: String,
    pub summary: String,
    pub source: String,
    pub outcome: String,
    pub created_at: String,
}

impl EventStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn connect(&self) -> rusqlite::Result<Connection> {
        let db = Connection::open(&self.path)?;
        db.busy_timeout(Duration::from_secs(10))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        Ok(db)
    }

    pub fn initialize(&self) -> rusqlite::Result<()> {
        let db = self.connect()?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                event_type TEXT NOT NULL,
                summary TEXT NOT NULL,
                source TEXT NOT NULL,
                outcome TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
            );
            CREATE INDEX IF NOT EXISTS idx_events_created_at ON events(created_at DESC);
            CREATE TABLE IF NOT EXISTS market_candles (
                pair TEXT NOT NULL, resolution_ms INTEGER NOT NULL, bucket_start_ms INTEGER NOT NULL,
                open REAL NOT NULL, high REAL NOT NULL, low REAL NOT NULL, close REAL NOT NULL,
                base_volume_xlm REAL NOT NULL, quote_volume_usdc REAL NOT NULL, trade_count INTEGER NOT NULL,
                source TEXT NOT NULL, retrieved_at_ms INTEGER NOT NULL,
                PRIMARY KEY(pair,resolution_ms,bucket_start_ms)
            );
            CREATE INDEX IF NOT EXISTS idx_market_candles_time ON market_candles(pair,resolution_ms,bucket_start_ms DESC);
            CREATE TABLE IF NOT EXISTS evidence (
                id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, source TEXT NOT NULL,
                source_key TEXT NOT NULL, event_time_ms INTEGER, ingested_at_ms INTEGER NOT NULL,
                schema_version TEXT NOT NULL, payload_json TEXT NOT NULL, confidence REAL,
                UNIQUE(source,source_key)
            );
            CREATE INDEX IF NOT EXISTS idx_evidence_event_time ON evidence(event_time_ms DESC);
            CREATE INDEX IF NOT EXISTS idx_evidence_kind_time ON evidence(kind,event_time_ms DESC);
            CREATE TABLE IF NOT EXISTS stellar_assets (
                asset_type TEXT NOT NULL, asset_code TEXT NOT NULL, asset_issuer TEXT NOT NULL,
                paging_token TEXT NOT NULL UNIQUE, num_claimable_balances INTEGER NOT NULL,
                num_contracts INTEGER NOT NULL, num_liquidity_pools INTEGER NOT NULL,
                accounts_json TEXT NOT NULL, balances_json TEXT NOT NULL, flags_json TEXT NOT NULL,
                updated_at_ms INTEGER NOT NULL,
                PRIMARY KEY(asset_type,asset_code,asset_issuer)
            );
            CREATE TABLE IF NOT EXISTS stellar_scan_state (
                stream TEXT PRIMARY KEY, cursor TEXT NOT NULL, updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS market_watermarks (
                pair TEXT NOT NULL, resolution_ms INTEGER NOT NULL, watermark_end_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL, PRIMARY KEY(pair,resolution_ms)
            );"
        )
    }

    pub fn append(
        &self,
        event_type: &str,
        summary: &str,
        source: &str,
        outcome: &str,
    ) -> rusqlite::Result<Event> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO events(event_type,summary,source,outcome) VALUES(?1,?2,?3,?4)",
            params![event_type, summary, source, outcome],
        )?;
        let id = tx.last_insert_rowid();
        let event = tx.query_row(
            "SELECT id,event_type,summary,source,outcome,created_at FROM events WHERE id=?1",
            [id],
            |r| {
                Ok(Event {
                    id: r.get(0)?,
                    event_type: r.get(1)?,
                    summary: r.get(2)?,
                    source: r.get(3)?,
                    outcome: r.get(4)?,
                    created_at: r.get(5)?,
                })
            },
        )?;
        tx.commit()?;
        Ok(event)
    }

    pub fn liquidity_pool_scan_cursor(&self) -> rusqlite::Result<Option<String>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT cursor FROM stellar_scan_state WHERE stream='liquidity_pools'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
    }

    pub fn operation_scan_cursor(&self) -> rusqlite::Result<Option<String>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT cursor FROM stellar_scan_state WHERE stream='operations'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
    }

    pub fn set_scan_cursor(
        &self,
        stream: &str,
        cursor: &str,
        scanned_at_ms: i64,
    ) -> rusqlite::Result<()> {
        let db = self.connect()?;
        db.execute(
            "INSERT INTO stellar_scan_state(stream,cursor,updated_at_ms) VALUES(?1,?2,?3) ON CONFLICT(stream) DO UPDATE SET cursor=excluded.cursor,updated_at_ms=excluded.updated_at_ms",
            params![stream,cursor,scanned_at_ms],
        )?;
        Ok(())
    }

    pub fn persist_liquidity_pool_page(
        &self,
        pools: &[StellarLiquidityPool],
        next_cursor: Option<&str>,
        has_more: bool,
        scanned_at_ms: i64,
    ) -> rusqlite::Result<usize> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let mut changed = 0;
        for pool in pools {
            let payload = serde_json::to_string(pool)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            changed += tx.execute(
                "INSERT INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES('stellar.liquidity_pool','stellar_horizon_liquidity_pools',?1,?2,?2,'1.0',?3,NULL) ON CONFLICT(source,source_key) DO UPDATE SET ingested_at_ms=excluded.ingested_at_ms,payload_json=excluded.payload_json",
                params![format!("{}:{}",pool.pool_id,pool.last_modified_ledger.unwrap_or(0)),scanned_at_ms,payload],
            )?;
        }
        tx.execute("DELETE FROM evidence WHERE kind='stellar.liquidity_pool' AND id NOT IN (SELECT id FROM evidence WHERE kind='stellar.liquidity_pool' ORDER BY id DESC LIMIT 20000)", [])?;
        if has_more {
            let cursor = next_cursor.ok_or(rusqlite::Error::InvalidQuery)?;
            tx.execute(
                "INSERT INTO stellar_scan_state(stream,cursor,updated_at_ms) VALUES('liquidity_pools',?1,?2) ON CONFLICT(stream) DO UPDATE SET cursor=excluded.cursor,updated_at_ms=excluded.updated_at_ms",
                params![cursor,scanned_at_ms],
            )?;
        } else {
            tx.execute(
                "DELETE FROM stellar_scan_state WHERE stream='liquidity_pools'",
                [],
            )?;
        }
        tx.commit()?;
        Ok(changed)
    }

    pub fn persist_operation_page(
        &self,
        records: &[StellarOperation],
        next_cursor: Option<&str>,
        scanned_at_ms: i64,
    ) -> rusqlite::Result<usize> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let mut changed = 0;
        for record in records {
            let payload = serde_json::to_value(record)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            let encoded = serde_json::to_string(&payload)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            changed += tx.execute(
                "INSERT INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES('stellar.operation','stellar_horizon_operations',?1,NULL,?2,'1.0',?3,NULL) ON CONFLICT(source,source_key) DO UPDATE SET ingested_at_ms=excluded.ingested_at_ms,payload_json=excluded.payload_json",
                params![record.paging_token,scanned_at_ms,encoded],
            )?;
        }
        tx.execute("DELETE FROM evidence WHERE kind='stellar.operation' AND id NOT IN (SELECT id FROM evidence WHERE kind='stellar.operation' ORDER BY id DESC LIMIT 50000)", [])?;
        if let Some(cursor) = next_cursor {
            tx.execute(
                "INSERT INTO stellar_scan_state(stream,cursor,updated_at_ms) VALUES('operations',?1,?2) ON CONFLICT(stream) DO UPDATE SET cursor=excluded.cursor,updated_at_ms=excluded.updated_at_ms",
                params![cursor,scanned_at_ms],
            )?;
        }
        tx.commit()?;
        Ok(changed)
    }

    pub fn asset_scan_cursor(&self) -> rusqlite::Result<Option<String>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT cursor FROM stellar_scan_state WHERE stream='assets'",
            [],
            |r| r.get::<_, String>(0),
        )
        .optional()
    }

    pub fn persist_asset_page(
        &self,
        assets: &[StellarAsset],
        next_cursor: Option<&str>,
        has_more: bool,
        scanned_at_ms: i64,
    ) -> rusqlite::Result<usize> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let mut changed = 0;
        for asset in assets {
            changed += tx.execute(
                "INSERT INTO stellar_assets(asset_type,asset_code,asset_issuer,paging_token,num_claimable_balances,num_contracts,num_liquidity_pools,accounts_json,balances_json,flags_json,updated_at_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11) ON CONFLICT(asset_type,asset_code,asset_issuer) DO UPDATE SET paging_token=excluded.paging_token,num_claimable_balances=excluded.num_claimable_balances,num_contracts=excluded.num_contracts,num_liquidity_pools=excluded.num_liquidity_pools,accounts_json=excluded.accounts_json,balances_json=excluded.balances_json,flags_json=excluded.flags_json,updated_at_ms=excluded.updated_at_ms",
                params![asset.asset_type,asset.asset_code,asset.asset_issuer,asset.paging_token,asset.num_claimable_balances,asset.num_contracts,asset.num_liquidity_pools,asset.accounts.to_string(),asset.balances.to_string(),asset.flags.to_string(),scanned_at_ms],
            )?;
            let payload = serde_json::to_string(asset)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            tx.execute(
                "INSERT INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES('stellar.asset','stellar_horizon_assets',?1,?2,?2,'1.0',?3,NULL) ON CONFLICT(source,source_key) DO UPDATE SET ingested_at_ms=excluded.ingested_at_ms,payload_json=excluded.payload_json",
                params![format!("{}:{}:{}:{}",asset.asset_type,asset.asset_code,asset.asset_issuer,scanned_at_ms.div_euclid(86_400_000)),scanned_at_ms,payload],
            )?;
        }
        tx.execute("DELETE FROM evidence WHERE kind='stellar.asset' AND id NOT IN (SELECT id FROM evidence WHERE kind='stellar.asset' ORDER BY id DESC LIMIT 20000)", [])?;
        if has_more {
            let cursor = next_cursor.ok_or(rusqlite::Error::InvalidQuery)?;
            tx.execute(
                "INSERT INTO stellar_scan_state(stream,cursor,updated_at_ms) VALUES('assets',?1,?2) ON CONFLICT(stream) DO UPDATE SET cursor=excluded.cursor,updated_at_ms=excluded.updated_at_ms",
                params![cursor,scanned_at_ms],
            )?;
        } else {
            tx.execute("DELETE FROM stellar_scan_state WHERE stream='assets'", [])?;
        }
        tx.commit()?;
        Ok(changed)
    }

    #[allow(dead_code)] // Used by the standalone arbitrage worker, not the HTTP runtime.
    pub fn clear_asset_catalogue(&self) -> rusqlite::Result<()> {
        let db = self.connect()?;
        db.execute("DELETE FROM stellar_assets", [])?;
        Ok(())
    }

    pub fn clear_scan_cursor(&self, stream: &str) -> rusqlite::Result<()> {
        let db = self.connect()?;
        db.execute("DELETE FROM stellar_scan_state WHERE stream=?1", [stream])?;
        Ok(())
    }

    pub fn tradable_assets(&self) -> rusqlite::Result<Vec<StellarAsset>> {
        let db = self.connect()?;
        let mut stmt = db.prepare(
            "SELECT asset_type,asset_code,asset_issuer,paging_token,num_claimable_balances,num_contracts,num_liquidity_pools,accounts_json,balances_json,flags_json FROM stellar_assets WHERE asset_type IN ('credit_alphanum4','credit_alphanum12') AND asset_code <> 'USDC' ORDER BY asset_code,asset_issuer"
        )?;
        let rows = stmt.query_map([], |row| {
            let accounts: String = row.get(7)?;
            let balances: String = row.get(8)?;
            let flags: String = row.get(9)?;
            let parse_json = |value: String| -> rusqlite::Result<serde_json::Value> {
                serde_json::from_str(&value).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            };
            Ok(StellarAsset {
                asset_type: row.get(0)?,
                asset_code: row.get(1)?,
                asset_issuer: row.get(2)?,
                paging_token: row.get(3)?,
                num_claimable_balances: row.get(4)?,
                num_contracts: row.get(5)?,
                num_liquidity_pools: row.get(6)?,
                claimable_balances_amount: None,
                contracts_amount: None,
                liquidity_pools_amount: None,
                accounts: parse_json(accounts)?,
                balances: parse_json(balances)?,
                flags: parse_json(flags)?,
            })
        })?;
        rows.collect()
    }

    pub fn scan_cursor(&self, stream: &str) -> rusqlite::Result<Option<String>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT cursor FROM stellar_scan_state WHERE stream=?1",
            [stream],
            |row| row.get::<_, String>(0),
        )
        .optional()
    }

    pub fn recent_evidence(&self, limit: u32) -> rusqlite::Result<Vec<serde_json::Value>> {
        let db = self.connect()?;
        let mut stmt = db.prepare("SELECT id,kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence FROM evidence ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map([limit], |r| {
            let payload: String = r.get(7)?;
            let payload: serde_json::Value = serde_json::from_str(&payload).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    7,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(serde_json::json!({
                "id":r.get::<_,i64>(0)?,"kind":r.get::<_,String>(1)?,
                "source":r.get::<_,String>(2)?,"source_key":r.get::<_,String>(3)?,
                "event_time_ms":r.get::<_,Option<i64>>(4)?,"ingested_at_ms":r.get::<_,i64>(5)?,
                "schema_version":r.get::<_,String>(6)?,"payload":payload,
                "confidence":r.get::<_,Option<f64>>(8)?
            }))
        })?;
        rows.collect()
    }

    pub fn evidence_count(&self) -> rusqlite::Result<u64> {
        let db = self.connect()?;
        db.query_row("SELECT COUNT(*) FROM evidence", [], |r| r.get(0))
    }

    pub fn asset_count(&self) -> rusqlite::Result<u64> {
        let db = self.connect()?;
        db.query_row("SELECT COUNT(*) FROM stellar_assets", [], |r| r.get(0))
    }

    pub fn upsert_candles(
        &self,
        candles: &[Candle],
        resolution_ms: i64,
        watermark_end_ms: i64,
        retrieved_at_ms: i64,
    ) -> rusqlite::Result<usize> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let mut changed = 0;
        for candle in candles {
            changed += tx.execute(
                "INSERT INTO market_candles(pair,resolution_ms,bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count,source,retrieved_at_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(pair,resolution_ms,bucket_start_ms) DO UPDATE SET open=excluded.open,high=excluded.high,low=excluded.low,close=excluded.close,base_volume_xlm=excluded.base_volume_xlm,quote_volume_usdc=excluded.quote_volume_usdc,trade_count=excluded.trade_count,source=excluded.source,retrieved_at_ms=excluded.retrieved_at_ms",
                params![candle.pair,candle.resolution_ms,candle.bucket_start_ms,candle.open,candle.high,candle.low,candle.close,candle.base_volume_xlm,candle.quote_volume_usdc,candle.trade_count,candle.source,retrieved_at_ms],
            )?;
            let payload = serde_json::to_string(candle)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            tx.execute(
                "INSERT INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES('market.candle','stellar_horizon_trade_aggregations',?1,?2,?3,'1.0',?4,1.0) ON CONFLICT(source,source_key) DO UPDATE SET event_time_ms=excluded.event_time_ms,ingested_at_ms=excluded.ingested_at_ms,payload_json=excluded.payload_json",
                params![format!("{}:{}:{}",candle.pair,candle.resolution_ms,candle.bucket_start_ms),candle.bucket_start_ms,retrieved_at_ms,payload],
            )?;
        }
        tx.execute(
            "DELETE FROM market_candles WHERE rowid IN (SELECT rowid FROM market_candles WHERE pair='XLM/USDC' AND resolution_ms=?1 ORDER BY bucket_start_ms DESC LIMIT -1 OFFSET 20000)",
            [resolution_ms],
        )?;
        tx.execute(
            "DELETE FROM evidence WHERE kind='market.candle' AND id NOT IN (SELECT id FROM evidence WHERE kind='market.candle' ORDER BY id DESC LIMIT 100000)",
            [],
        )?;
        tx.execute(
            "INSERT INTO market_watermarks(pair,resolution_ms,watermark_end_ms,updated_at_ms) VALUES('XLM/USDC',?1,?2,?3) ON CONFLICT(pair,resolution_ms) DO UPDATE SET watermark_end_ms=MAX(watermark_end_ms,excluded.watermark_end_ms),updated_at_ms=excluded.updated_at_ms",
            params![resolution_ms,watermark_end_ms,retrieved_at_ms],
        )?;
        tx.commit()?;
        Ok(changed)
    }

    pub fn candle_watermark(&self, resolution_ms: i64) -> rusqlite::Result<Option<i64>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT watermark_end_ms FROM market_watermarks WHERE pair='XLM/USDC' AND resolution_ms=?1",
            [resolution_ms], |r| r.get(0)
        ).optional()
    }

    pub fn latest_candles(&self, resolution_ms: i64, limit: u32) -> rusqlite::Result<Vec<Candle>> {
        let db = self.connect()?;
        let mut stmt = db.prepare("SELECT bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count FROM (SELECT bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count FROM market_candles WHERE pair='XLM/USDC' AND resolution_ms=?1 ORDER BY bucket_start_ms DESC LIMIT ?2) ORDER BY bucket_start_ms ASC")?;
        let rows = stmt.query_map(params![resolution_ms, limit], |r| {
            Ok(Candle {
                pair: "XLM/USDC",
                resolution_ms,
                bucket_start_ms: r.get(0)?,
                open: r.get(1)?,
                high: r.get(2)?,
                low: r.get(3)?,
                close: r.get(4)?,
                base_volume_xlm: r.get(5)?,
                quote_volume_usdc: r.get(6)?,
                trade_count: r.get(7)?,
                source: "stellar_horizon_trade_aggregations",
            })
        })?;
        rows.collect()
    }

    pub fn evidence_bundle_is_fresh(
        &self,
        ids: &[i64],
        now_ms: i64,
        max_age_ms: i64,
    ) -> rusqlite::Result<bool> {
        if ids.is_empty() || max_age_ms <= 0 {
            return Ok(false);
        }
        let db = self.connect()?;
        let mut has_portfolio = false;
        let mut has_market = false;
        for id in ids {
            let row: Option<(String, i64, String)> = db
                .query_row(
                    "SELECT kind,ingested_at_ms,payload_json FROM evidence WHERE id=?1",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((kind, ingested_at_ms, payload_json)) = row else {
                return Ok(false);
            };
            let age = now_ms.saturating_sub(ingested_at_ms);
            if age < 0 || age > max_age_ms {
                return Ok(false);
            }
            if kind == "portfolio.observation" {
                let payload: serde_json::Value =
                    serde_json::from_str(&payload_json).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            2,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?;
                if payload
                    .get("portfolio_complete_for_live_risk")
                    .and_then(|v| v.as_bool())
                    != Some(true)
                {
                    return Ok(false);
                }
                has_portfolio = true;
            }
            if matches!(
                kind.as_str(),
                "market.analysis" | "market.features" | "market.snapshot"
            ) {
                has_market = true;
            }
        }
        Ok(has_portfolio && has_market)
    }

    pub fn record_evidence_once(
        &self,
        kind: &str,
        source: &str,
        source_key: &str,
        event_time_ms: Option<i64>,
        ingested_at_ms: i64,
        payload: &serde_json::Value,
    ) -> rusqlite::Result<bool> {
        let encoded = serde_json::to_string(payload)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES(?1,?2,?3,?4,?5,'1.0',?6,NULL)",
            params![kind,source,source_key,event_time_ms,ingested_at_ms,encoded],
        )? == 1;
        tx.execute(
            "DELETE FROM evidence WHERE kind=?1 AND id NOT IN (SELECT id FROM evidence WHERE kind=?1 ORDER BY id DESC LIMIT 5000)",
            [kind],
        )?;
        tx.commit()?;
        Ok(inserted)
    }

    pub fn record_evidence(
        &self,
        kind: &str,
        source: &str,
        source_key: &str,
        event_time_ms: Option<i64>,
        ingested_at_ms: i64,
        payload: &serde_json::Value,
    ) -> rusqlite::Result<()> {
        let encoded = serde_json::to_string(payload)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let db = self.connect()?;
        db.execute(
            "INSERT INTO evidence(kind,source,source_key,event_time_ms,ingested_at_ms,schema_version,payload_json,confidence) VALUES(?1,?2,?3,?4,?5,'1.0',?6,NULL) ON CONFLICT(source,source_key) DO UPDATE SET kind=excluded.kind,event_time_ms=excluded.event_time_ms,ingested_at_ms=excluded.ingested_at_ms,payload_json=excluded.payload_json",
            params![kind,source,source_key,event_time_ms,ingested_at_ms,encoded],
        )?;
        if kind != "arbitrage.discovery_path" {
            db.execute(
                "DELETE FROM evidence WHERE kind=?1 AND id NOT IN (SELECT id FROM evidence WHERE kind=?1 ORDER BY id DESC LIMIT 5000)",
                [kind],
            )?;
        }
        Ok(())
    }

    pub fn recent_candles(
        &self,
        resolution_ms: i64,
        start_ms: i64,
        end_ms: i64,
        limit: u32,
    ) -> rusqlite::Result<Vec<Candle>> {
        let db = self.connect()?;
        let mut stmt = db.prepare("SELECT bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count FROM market_candles WHERE pair='XLM/USDC' AND resolution_ms=?1 AND bucket_start_ms>=?2 AND bucket_start_ms<?3 ORDER BY bucket_start_ms ASC LIMIT ?4")?;
        let rows = stmt.query_map(params![resolution_ms, start_ms, end_ms, limit], |r| {
            Ok(Candle {
                pair: "XLM/USDC",
                resolution_ms,
                bucket_start_ms: r.get(0)?,
                open: r.get(1)?,
                high: r.get(2)?,
                low: r.get(3)?,
                close: r.get(4)?,
                base_volume_xlm: r.get(5)?,
                quote_volume_usdc: r.get(6)?,
                trade_count: r.get(7)?,
                source: "stellar_horizon_trade_aggregations",
            })
        })?;
        rows.collect()
    }

    pub fn recent(&self, limit: u32) -> rusqlite::Result<Vec<Event>> {
        let db = self.connect()?;
        let mut stmt = db.prepare(
            "SELECT id,event_type,summary,source,outcome,created_at FROM events ORDER BY id DESC LIMIT ?1"
        )?;
        let rows = stmt.query_map([limit], |r| {
            Ok(Event {
                id: r.get(0)?,
                event_type: r.get(1)?,
                summary: r.get(2)?,
                source: r.get(3)?,
                outcome: r.get(4)?,
                created_at: r.get(5)?,
            })
        })?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asset_catalogue_persists_all_assets_and_pair_checkpoint() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("assets.db"));
        store.initialize().unwrap();
        let asset = StellarAsset {
            asset_type: "credit_alphanum4".into(),
            asset_code: "TEST".into(),
            asset_issuer: "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF".into(),
            paging_token: "12345".into(),
            num_claimable_balances: 0,
            num_contracts: 0,
            num_liquidity_pools: 2,
            claimable_balances_amount: None,
            contracts_amount: None,
            liquidity_pools_amount: None,
            accounts: serde_json::json!({"authorized": 42}),
            balances: serde_json::json!({"authorized": "1000"}),
            flags: serde_json::json!({"auth_required": false}),
        };
        assert_eq!(
            store
                .persist_asset_page(&[asset], Some("12345"), true, 10)
                .unwrap(),
            1
        );
        assert_eq!(store.asset_scan_cursor().unwrap().as_deref(), Some("12345"));
        let assets = store.tradable_assets().unwrap();
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].asset_code, "TEST");
        assert_eq!(assets[0].accounts["authorized"], 42);
        store.set_scan_cursor("arbitrage_pairs", "17", 11).unwrap();
        assert_eq!(
            store.scan_cursor("arbitrage_pairs").unwrap().as_deref(),
            Some("17")
        );
        store.clear_scan_cursor("arbitrage_pairs").unwrap();
        assert_eq!(store.scan_cursor("arbitrage_pairs").unwrap(), None);
    }

    #[test]
    fn candle_upsert_is_idempotent_and_watermark_is_monotonic() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("candles.db"));
        store.initialize().unwrap();
        let candle = Candle {
            pair: "XLM/USDC",
            resolution_ms: 60_000,
            bucket_start_ms: 120_000,
            open: 1.0,
            high: 1.1,
            low: 0.9,
            close: 1.05,
            base_volume_xlm: 100.0,
            quote_volume_usdc: 105.0,
            trade_count: 4,
            source: "stellar_horizon_trade_aggregations",
        };
        assert_eq!(
            store
                .upsert_candles(std::slice::from_ref(&candle), 60_000, 180_000, 200_000)
                .unwrap(),
            1
        );
        assert_eq!(
            store
                .upsert_candles(&[candle], 60_000, 150_000, 210_000)
                .unwrap(),
            1
        );
        assert_eq!(store.candle_watermark(60_000).unwrap(), Some(180_000));
        let rows = store.recent_candles(60_000, 0, 300_000, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].close, 1.05);
        assert_eq!(store.evidence_count().unwrap(), 1);
        let evidence = store.recent_evidence(10).unwrap();
        assert_eq!(evidence.len(), 1);
        assert_eq!(evidence[0]["kind"], "market.candle");
    }

    #[test]
    fn empty_candle_window_still_advances_checkpoint() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("empty.db"));
        store.initialize().unwrap();
        assert_eq!(
            store
                .upsert_candles(&[], 300_000, 900_000, 1_000_000)
                .unwrap(),
            0
        );
        assert_eq!(store.candle_watermark(300_000).unwrap(), Some(900_000));
    }

    #[test]
    fn sqlite_event_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("test.db"));
        store.initialize().unwrap();
        let created = store
            .append("test.event", "hello", "test", "success")
            .unwrap();
        let events = store.recent(10).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, created.id);
        assert_eq!(events[0].summary, "hello");
    }
    #[test]
    fn transaction_evidence_bundle_requires_fresh_complete_portfolio_and_market() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("evidence-gate.db"));
        store.initialize().unwrap();
        let now = 1_800_000_000_000_i64;
        let portfolio = serde_json::json!({"portfolio_complete_for_live_risk":false});
        let market = serde_json::json!({"pair":"XLM/USDC"});
        store
            .record_evidence(
                "portfolio.observation",
                "test",
                "portfolio",
                Some(now),
                now,
                &portfolio,
            )
            .unwrap();
        store
            .record_evidence("market.analysis", "test", "market", Some(now), now, &market)
            .unwrap();
        let rows = store.recent_evidence(10).unwrap();
        let portfolio_id = rows
            .iter()
            .find(|r| r["kind"] == "portfolio.observation")
            .unwrap()["id"]
            .as_i64()
            .unwrap();
        let market_id = rows
            .iter()
            .find(|r| r["kind"] == "market.analysis")
            .unwrap()["id"]
            .as_i64()
            .unwrap();
        assert!(
            !store
                .evidence_bundle_is_fresh(&[portfolio_id, market_id], now, 120_000)
                .unwrap()
        );
        let complete = serde_json::json!({"portfolio_complete_for_live_risk":true});
        store
            .record_evidence(
                "portfolio.observation",
                "test",
                "portfolio-complete",
                Some(now),
                now,
                &complete,
            )
            .unwrap();
        let rows = store.recent_evidence(10).unwrap();
        let portfolio_id = rows
            .iter()
            .find(|r| r["kind"] == "portfolio.observation")
            .unwrap()["id"]
            .as_i64()
            .unwrap();
        let market_id = rows
            .iter()
            .find(|r| r["kind"] == "market.analysis")
            .unwrap()["id"]
            .as_i64()
            .unwrap();
        assert!(
            store
                .evidence_bundle_is_fresh(&[portfolio_id, market_id], now, 120_000)
                .unwrap()
        );
    }
}
