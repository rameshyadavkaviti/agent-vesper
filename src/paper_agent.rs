//! Autonomous, persistent paper-trading agent. Uses public Stellar Mainnet market data only.
use crate::market::{CandleResolution, MarketClient};
use rusqlite::{Connection, params};
use serde::Serialize;
use serde_json::json;
use std::{path::PathBuf, time::Duration};

const INITIAL_CASH: f64 = 10_000.0;
const FEE_BPS: f64 = 10.0;
const SLIPPAGE_BPS: f64 = 5.0;
const ALLOCATION: f64 = 0.10;
const MAX_POSITION_FRACTION: f64 = 0.25;

#[derive(Clone)]
pub struct PaperAgent { path: PathBuf }

#[derive(Serialize)]
pub struct PaperSnapshot {
    pub mode: &'static str, pub network_data: &'static str, pub pair: &'static str,
    pub initial_cash_usdc: f64, pub cash_usdc: f64, pub xlm_quantity: f64,
    pub mark_price_usdc: f64, pub equity_usdc: f64, pub realized_pnl_usdc: f64,
    pub unrealized_pnl_usdc: f64, pub total_fees_usdc: f64, pub return_pct: f64,
    pub peak_equity_usdc: f64, pub max_drawdown_pct: f64, pub trades: i64,
    pub wins: i64, pub losses: i64, pub last_decision: Option<String>,
    pub last_cycle_ms: Option<i64>, pub status: &'static str,
}

impl PaperAgent {
    pub fn new(path: PathBuf) -> Result<Self,String> {
        let this=Self{path};
        let db=this.db().map_err(|e|e.to_string())?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS paper_account(id INTEGER PRIMARY KEY CHECK(id=1), initial_cash REAL NOT NULL, cash REAL NOT NULL, xlm REAL NOT NULL, realized REAL NOT NULL, fees REAL NOT NULL, peak_equity REAL NOT NULL, max_drawdown REAL NOT NULL, last_price REAL NOT NULL DEFAULT 0, last_cycle_ms INTEGER); CREATE TABLE IF NOT EXISTS paper_trades(id INTEGER PRIMARY KEY AUTOINCREMENT, side TEXT NOT NULL, quantity REAL NOT NULL, price REAL NOT NULL, fee REAL NOT NULL, pnl REAL, reason TEXT NOT NULL, created_at_ms INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS paper_decisions(id INTEGER PRIMARY KEY AUTOINCREMENT, action TEXT NOT NULL, reason TEXT NOT NULL, confidence REAL NOT NULL, price REAL, fast_sma REAL, slow_sma REAL, evidence_json TEXT NOT NULL, created_at_ms INTEGER NOT NULL); INSERT OR IGNORE INTO paper_account(id,initial_cash,cash,xlm,realized,fees,peak_equity,max_drawdown) VALUES(1,10000,10000,0,0,0,10000,0);").map_err(|e|e.to_string())?;
        Ok(this)
    }
    fn db(&self)->rusqlite::Result<Connection>{let d=Connection::open(&self.path)?;d.busy_timeout(Duration::from_secs(10))?;d.pragma_update(None,"journal_mode","WAL")?;Ok(d)}
    pub async fn run_cycle(&self, market:&MarketClient)->Result<serde_json::Value,String>{
        let now=now_ms();
        let res=CandleResolution::parse("1h").ok_or("unsupported_resolution")?;
        let end=now.div_euclid(res.millis)*res.millis;
        let start=end.saturating_sub(res.millis*80);
        let candles=market.trade_candles(res,start,end).await?;
        let book=market.xlm_usdc().await?;
        let price=book.mid_price.ok_or("market_mid_price_unavailable")?;
        if !price.is_finite() || price<=0.0 {return Err("invalid_market_price".into())}
        let mut db=self.db().map_err(|e|e.to_string())?;
        let tx=db.transaction().map_err(|e|e.to_string())?;
        let (_initial,cash,xlm,realized,fees,peak,dd):(f64,f64,f64,f64,f64,f64,f64)=tx.query_row("SELECT initial_cash,cash,xlm,realized,fees,peak_equity,max_drawdown FROM paper_account WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))).map_err(|e|e.to_string())?;
        let mut action="HOLD"; let mut reason=String::from("Insufficient complete 1h candle history for 5/20 SMA.");
        let mut fast=None; let mut slow=None; let mut confidence=0.0;
        let mut new_cash=cash; let mut new_xlm=xlm; let mut new_realized=realized; let mut new_fees=fees;
        let mut new_peak=peak; let mut new_dd=dd;
        if candles.len()>=21 {
            let closes:Vec<f64>=candles.iter().map(|c|c.close).collect();
            let f=closes[closes.len()-5..].iter().sum::<f64>()/5.0;
            let s=closes[closes.len()-20..].iter().sum::<f64>()/20.0;
            fast=Some(f); slow=Some(s);
            let spread=book.spread_bps.unwrap_or(f64::INFINITY);
            let equity=cash+xlm*price;
            let current_dd=if peak>0.0{((peak-equity)/peak*100.0).max(0.0)}else{0.0};
            if spread>100.0 {reason=format!("ABSTAIN: spread {:.1} bps exceeds 100 bps guard.",spread);}
            else if current_dd>=5.0 {reason="ABSTAIN: paper portfolio drawdown reached 5% safety threshold.".into();}
            else if f>s && xlm<=1e-12 {
                let budget=(equity*ALLOCATION).min(equity*MAX_POSITION_FRACTION).min(cash);
                let fill=price*(1.0+SLIPPAGE_BPS/10000.0);
                let qty=budget/(1.0+FEE_BPS/10000.0)/fill;
                let fee=qty*fill*FEE_BPS/10000.0;
                if qty>0.0 && budget<=cash {
                    new_cash-=qty*fill+fee; new_xlm+=qty; new_fees+=fee;
                    action="BUY"; confidence=0.55_f64.min(((f/s-1.0).abs()*100.0).max(0.1));
                    reason=format!("5h SMA {:.6} above 20h SMA {:.6}; simulated buy with 10% equity target, fee and slippage included.",f,s);
                    tx.execute("INSERT INTO paper_trades(side,quantity,price,fee,pnl,reason,created_at_ms) VALUES('BUY',?1,?2,?3,NULL,?4,?5)",params![qty,fill,fee,reason,now]).map_err(|e|e.to_string())?;
                } else {reason="ABSTAIN: insufficient virtual cash for bounded entry.".into();}
            } else if f<=s && xlm>1e-12 {
                let fill=price*(1.0-SLIPPAGE_BPS/10000.0);
                let proceeds=xlm*fill; let fee=proceeds*FEE_BPS/10000.0;
                let (avg_cost,entry_fee):(f64,f64) = tx.query_row("SELECT price,fee FROM paper_trades WHERE side='BUY' ORDER BY id DESC LIMIT 1",[],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|e|e.to_string())?;
                let pnl=proceeds-fee-xlm*avg_cost-entry_fee;
                new_cash+=proceeds-fee; new_xlm=0.0; new_realized+=pnl; new_fees+=fee;
                action="SELL"; confidence=0.55; reason=format!("5h SMA {:.6} at/below 20h SMA {:.6}; close paper position.",f,s);
                tx.execute("INSERT INTO paper_trades(side,quantity,price,fee,pnl,reason,created_at_ms) VALUES('SELL',?1,?2,?3,?4,?5,?6)",params![xlm,fill,fee,pnl,reason,now]).map_err(|e|e.to_string())?;
            } else {reason=format!("5h SMA {:.6}, 20h SMA {:.6}; no position change required.",f,s); confidence=0.35;}
            let eq=new_cash+new_xlm*price;
            new_peak=new_peak.max(eq);
            new_dd=new_dd.max(if new_peak>0.0{(new_peak-eq)/new_peak*100.0}else{0.0});
        }
        let evidence=json!({"source":"Stellar Horizon Mainnet XLM/USDC trade aggregations and order book","network":"stellar-mainnet","resolution":"1h","candles":candles.len(),"latest_candle_ms":candles.last().map(|c|c.bucket_start_ms),"mid_price":price,"spread_bps":book.spread_bps,"fast_sma":fast,"slow_sma":slow,"fee_bps":FEE_BPS,"slippage_bps":SLIPPAGE_BPS,"execution":"local virtual ledger only; no Stellar transaction created"});
        tx.execute("INSERT INTO paper_decisions(action,reason,confidence,price,fast_sma,slow_sma,evidence_json,created_at_ms) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![action,reason,confidence,price,fast,slow,evidence.to_string(),now]).map_err(|e|e.to_string())?;
        tx.execute("UPDATE paper_account SET cash=?1,xlm=?2,realized=?3,fees=?4,peak_equity=?5,max_drawdown=?6,last_price=?7,last_cycle_ms=?8 WHERE id=1",params![new_cash,new_xlm,new_realized,new_fees,new_peak,new_dd,price,now]).map_err(|e|e.to_string())?;
        tx.commit().map_err(|e|e.to_string())?;
        Ok(json!({"action":action,"reason":reason,"confidence":confidence,"price":price,"candles":candles.len(),"network":"stellar-mainnet","execution":"paper_only"}))
    }
    pub fn snapshot(&self)->Result<PaperSnapshot,String>{
        let db=self.db().map_err(|e|e.to_string())?;
        let (initial,cash,xlm,realized,fees,peak,dd,price,last):(f64,f64,f64,f64,f64,f64,f64,f64,Option<i64>)=db.query_row("SELECT initial_cash,cash,xlm,realized,fees,peak_equity,max_drawdown,last_price,last_cycle_ms FROM paper_account WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?))).map_err(|e|e.to_string())?;
        let (trades,wins,losses):(i64,i64,i64)=db.query_row("SELECT COUNT(*),COALESCE(SUM(CASE WHEN pnl>0 THEN 1 ELSE 0 END),0),COALESCE(SUM(CASE WHEN pnl<=0 AND pnl IS NOT NULL THEN 1 ELSE 0 END),0) FROM paper_trades WHERE side='SELL'",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|e|e.to_string())?;
        let last_decision:Option<String>=db.query_row("SELECT action || ': ' || reason FROM paper_decisions ORDER BY id DESC LIMIT 1",[],|r|r.get(0)).ok();
        let equity=cash+xlm*price;
        Ok(PaperSnapshot{mode:"paper_trading",network_data:"stellar_mainnet_live",pair:"XLM/USDC",initial_cash_usdc:initial,cash_usdc:cash,xlm_quantity:xlm,mark_price_usdc:price,equity_usdc:equity,realized_pnl_usdc:realized,unrealized_pnl_usdc:equity-initial-realized, total_fees_usdc:fees,return_pct:if initial>0.0{(equity/initial-1.0)*100.0}else{0.0},peak_equity_usdc:peak,max_drawdown_pct:dd,trades,wins,losses,last_decision,last_cycle_ms:last,status:if last.is_some(){"running"}else{"awaiting_first_cycle"}})
    }
    pub fn decisions(&self,limit:u32)->Result<Vec<serde_json::Value>,String>{
        let db=self.db().map_err(|e|e.to_string())?;
        let mut st=db.prepare("SELECT id,action,reason,confidence,price,fast_sma,slow_sma,evidence_json,created_at_ms FROM paper_decisions ORDER BY id DESC LIMIT ?1").map_err(|e|e.to_string())?;
        let rows=st.query_map([limit.min(200)],|r|{let ev:String=r.get(7)?;let ev:serde_json::Value=serde_json::from_str(&ev).unwrap_or(serde_json::Value::Null);Ok(json!({"id":r.get::<_,i64>(0)?,"action":r.get::<_,String>(1)?,"reason":r.get::<_,String>(2)?,"confidence":r.get::<_,f64>(3)?,"price":r.get::<_,Option<f64>>(4)?,"fast_sma":r.get::<_,Option<f64>>(5)?,"slow_sma":r.get::<_,Option<f64>>(6)?,"evidence":ev,"created_at_ms":r.get::<_,i64>(8)?}))}).map_err(|e|e.to_string())?;
        rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
    }
}
fn now_ms()->i64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64}
