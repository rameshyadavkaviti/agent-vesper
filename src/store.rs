use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use crate::market::Candle;
use std::{path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct EventStore { path: PathBuf }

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
    pub fn new(path: PathBuf) -> Self { Self { path } }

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
            CREATE TABLE IF NOT EXISTS market_watermarks (
                pair TEXT NOT NULL, resolution_ms INTEGER NOT NULL, last_bucket_start_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL, PRIMARY KEY(pair,resolution_ms)
            );"
        )
    }

    pub fn append(&self, event_type: &str, summary: &str, source: &str, outcome: &str) -> rusqlite::Result<Event> {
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
            |r| Ok(Event {
                id: r.get(0)?, event_type: r.get(1)?, summary: r.get(2)?,
                source: r.get(3)?, outcome: r.get(4)?, created_at: r.get(5)?
            }),
        )?;
        tx.commit()?;
        Ok(event)
    }


    pub fn upsert_candles(&self, candles: &[Candle], resolution_ms: i64, watermark_end_ms: i64, retrieved_at_ms: i64) -> rusqlite::Result<usize> {
        let mut db = self.connect()?;
        let tx = db.transaction()?;
        let mut changed = 0;
        for candle in candles {
            changed += tx.execute(
                "INSERT INTO market_candles(pair,resolution_ms,bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count,source,retrieved_at_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12) ON CONFLICT(pair,resolution_ms,bucket_start_ms) DO UPDATE SET open=excluded.open,high=excluded.high,low=excluded.low,close=excluded.close,base_volume_xlm=excluded.base_volume_xlm,quote_volume_usdc=excluded.quote_volume_usdc,trade_count=excluded.trade_count,source=excluded.source,retrieved_at_ms=excluded.retrieved_at_ms",
                params![candle.pair,candle.resolution_ms,candle.bucket_start_ms,candle.open,candle.high,candle.low,candle.close,candle.base_volume_xlm,candle.quote_volume_usdc,candle.trade_count,candle.source,retrieved_at_ms],
            )?;
        }
        tx.execute(
            "INSERT INTO market_watermarks(pair,resolution_ms,last_bucket_start_ms,updated_at_ms) VALUES('XLM/USDC',?1,?2,?3) ON CONFLICT(pair,resolution_ms) DO UPDATE SET last_bucket_start_ms=MAX(last_bucket_start_ms,excluded.last_bucket_start_ms),updated_at_ms=excluded.updated_at_ms",
            params![resolution_ms,watermark_end_ms,retrieved_at_ms],
        )?;
        tx.commit()?;
        Ok(changed)
    }

    pub fn candle_watermark(&self, resolution_ms: i64) -> rusqlite::Result<Option<i64>> {
        let db = self.connect()?;
        db.query_row(
            "SELECT last_bucket_start_ms FROM market_watermarks WHERE pair='XLM/USDC' AND resolution_ms=?1",
            [resolution_ms], |r| r.get(0)
        ).optional()
    }

    pub fn recent_candles(&self, resolution_ms: i64, start_ms: i64, end_ms: i64, limit: u32) -> rusqlite::Result<Vec<Candle>> {
        let db = self.connect()?;
        let mut stmt = db.prepare("SELECT bucket_start_ms,open,high,low,close,base_volume_xlm,quote_volume_usdc,trade_count FROM market_candles WHERE pair='XLM/USDC' AND resolution_ms=?1 AND bucket_start_ms>=?2 AND bucket_start_ms<?3 ORDER BY bucket_start_ms ASC LIMIT ?4")?;
        let rows = stmt.query_map(params![resolution_ms,start_ms,end_ms,limit], |r| Ok(Candle {
            pair: "XLM/USDC", resolution_ms, bucket_start_ms:r.get(0)?,
            open:r.get(1)?, high:r.get(2)?, low:r.get(3)?, close:r.get(4)?,
            base_volume_xlm:r.get(5)?, quote_volume_usdc:r.get(6)?, trade_count:r.get(7)?,
            source: "stellar_horizon_trade_aggregations",
        }))?;
        rows.collect()
    }

    pub fn recent(&self, limit: u32) -> rusqlite::Result<Vec<Event>> {
        let db = self.connect()?;
        let mut stmt = db.prepare(
            "SELECT id,event_type,summary,source,outcome,created_at FROM events ORDER BY id DESC LIMIT ?1"
        )?;
        let rows = stmt.query_map([limit], |r| Ok(Event {
            id: r.get(0)?, event_type: r.get(1)?, summary: r.get(2)?,
            source: r.get(3)?, outcome: r.get(4)?, created_at: r.get(5)?
        }))?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn candle_upsert_is_idempotent_and_watermark_is_monotonic() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("candles.db"));
        store.initialize().unwrap();
        let candle = Candle {
            pair: "XLM/USDC", resolution_ms: 60_000, bucket_start_ms: 120_000,
            open: 1.0, high: 1.1, low: 0.9, close: 1.05,
            base_volume_xlm: 100.0, quote_volume_usdc: 105.0,
            trade_count: 4, source: "stellar_horizon_trade_aggregations",
        };
        assert_eq!(store.upsert_candles(&[candle.clone()], 60_000, 180_000, 200_000).unwrap(), 1);
        assert_eq!(store.upsert_candles(&[candle], 60_000, 150_000, 210_000).unwrap(), 1);
        assert_eq!(store.candle_watermark(60_000).unwrap(), Some(180_000));
        let rows = store.recent_candles(60_000, 0, 300_000, 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].close, 1.05);
    }

    #[test]
    fn empty_candle_window_still_advances_checkpoint() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("empty.db"));
        store.initialize().unwrap();
        assert_eq!(store.upsert_candles(&[], 300_000, 900_000, 1_000_000).unwrap(), 0);
        assert_eq!(store.candle_watermark(300_000).unwrap(), Some(900_000));
    }

    #[test]
    fn sqlite_event_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let store = EventStore::new(dir.path().join("test.db"));
        store.initialize().unwrap();
        let created = store.append("test.event", "hello", "test", "success").unwrap();
        let events = store.recent(10).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, created.id);
        assert_eq!(events[0].summary, "hello");
    }
}
