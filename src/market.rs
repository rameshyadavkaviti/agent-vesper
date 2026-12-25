use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const USDC_ISSUER: &str = "GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN";

#[derive(Clone)]
pub struct MarketClient {
    http: reqwest::Client,
    horizon_url: String,
}

#[derive(Debug, Deserialize)]
struct OrderBook {
    #[serde(default)]
    bids: Vec<BookLevel>,
    #[serde(default)]
    asks: Vec<BookLevel>,
}

#[derive(Debug, Deserialize)]
struct BookLevel {
    price: String,
    amount: String,
}

#[derive(Debug, Serialize)]
pub struct MarketSnapshot {
    pub schema_version: &'static str,
    pub pair: &'static str,
    pub network: &'static str,
    pub source: String,
    pub retrieved_at_unix_ms: u128,
    pub latest_ledger: Option<u32>,
    pub best_bid: Option<f64>,
    pub best_ask: Option<f64>,
    pub mid_price: Option<f64>,
    pub spread_bps: Option<f64>,
    pub bid_depth_xlm: f64,
    pub ask_depth_xlm: f64,
    pub bid_levels: usize,
    pub ask_levels: usize,
    pub status: &'static str,
    pub limitations: Vec<&'static str>,
}

impl MarketClient {
    pub fn new(horizon_url: String) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .user_agent(concat!("vesper-runtime/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("HTTP client initialization: {e}"))?;
        Ok(Self { http, horizon_url: horizon_url.trim_end_matches('/').to_owned() })
    }

    pub async fn xlm_usdc(&self) -> Result<MarketSnapshot, String> {
        let url = format!("{}/order_book", self.horizon_url);
        let response = self.http.get(&url)
            .query(&[
                ("selling_asset_type", "native"),
                ("buying_asset_type", "credit_alphanum4"),
                ("buying_asset_code", "USDC"),
                ("buying_asset_issuer", USDC_ISSUER),
                ("limit", "20"),
            ])
            .send().await.map_err(|e| format!("Horizon request: {e}"))?;
        let latest_ledger = response.headers().get("X-Ledger")
            .and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u32>().ok());
        let source = response.url().to_string();
        let book: OrderBook = response.error_for_status()
            .map_err(|e| format!("Horizon HTTP status: {e}"))?
            .json().await.map_err(|e| format!("Horizon response JSON: {e}"))?;
        let (best_bid, best_ask, bid_depth_xlm, ask_depth_xlm) = analyze(&book)?;
        let mid_price = match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        };
        let spread_bps = match (best_bid, best_ask, mid_price) {
            (Some(bid), Some(ask), Some(mid)) if mid > 0.0 => Some((ask - bid) / mid * 10_000.0),
            _ => None,
        };
        let retrieved_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
            .map_err(|e| format!("System clock: {e}"))?.as_millis();
        let status = if best_bid.is_some() && best_ask.is_some() { "complete" } else { "partial" };
        Ok(MarketSnapshot {
            schema_version: "1.0", pair: "XLM/USDC", network: "stellar-mainnet",
            source, retrieved_at_unix_ms, latest_ledger, best_bid, best_ask, mid_price,
            spread_bps, bid_depth_xlm, ask_depth_xlm,
            bid_levels: book.bids.len(), ask_levels: book.asks.len(), status,
            limitations: vec![
                "This is the Stellar-native order book only, not a consolidated cross-venue price.",
                "Depth sums the returned top 20 levels and is not a full-market liquidity measure.",
                "An empty or one-sided book is partial evidence and must not be treated as a tradable quote.",
                "A locked or crossed book is rejected as invalid market data.",
            ],
        })
    }
}

fn analyze(book: &OrderBook) -> Result<(Option<f64>, Option<f64>, f64, f64), String> {
    let parse = |level: &BookLevel| -> Result<(f64, f64), String> {
        let price = level.price.parse::<f64>().map_err(|e| format!("Invalid order-book price: {e}"))?;
        let amount = level.amount.parse::<f64>().map_err(|e| format!("Invalid order-book amount: {e}"))?;
        if !price.is_finite() || price <= 0.0 || !amount.is_finite() || amount <= 0.0 {
            return Err("Non-finite or out-of-range order-book value".into());
        }
        Ok((price, amount))
    };
    let bids = book.bids.iter().map(parse).collect::<Result<Vec<_>, _>>()?;
    let asks = book.asks.iter().map(parse).collect::<Result<Vec<_>, _>>()?;
    let best_bid = bids.iter().map(|(p, _)| *p).reduce(f64::max);
    let best_ask = asks.iter().map(|(p, _)| *p).reduce(f64::min);
    if let (Some(bid), Some(ask)) = (best_bid, best_ask) {
        if bid >= ask {
            return Err("Locked or crossed order book: best bid must be below best ask".into());
        }
    }
    let bid_depth = bids.iter().map(|(_, amount)| amount).sum();
    let ask_depth = asks.iter().map(|(_, amount)| amount).sum();
    Ok((best_bid, best_ask, bid_depth, ask_depth))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_best_prices_and_depth() {
        let book = OrderBook {
            bids: vec![
                BookLevel { price: "0.99".into(), amount: "10".into() },
                BookLevel { price: "1.00".into(), amount: "20".into() },
            ],
            asks: vec![
                BookLevel { price: "1.02".into(), amount: "5".into() },
                BookLevel { price: "1.01".into(), amount: "7".into() },
            ],
        };
        let (bid, ask, bid_depth, ask_depth) = analyze(&book).unwrap();
        assert_eq!(bid, Some(1.0));
        assert_eq!(ask, Some(1.01));
        assert_eq!(bid_depth, 30.0);
        assert_eq!(ask_depth, 12.0);
    }

    #[test]
    fn rejects_non_positive_prices_and_zero_amounts() {
        let invalid_price = OrderBook {
            bids: vec![BookLevel { price: "0".into(), amount: "1".into() }],
            asks: vec![],
        };
        let zero_amount = OrderBook {
            bids: vec![BookLevel { price: "1".into(), amount: "0".into() }],
            asks: vec![],
        };
        assert!(analyze(&invalid_price).is_err());
        assert!(analyze(&zero_amount).is_err());
    }

    #[test]
    fn rejects_locked_or_crossed_books() {
        let locked = OrderBook {
            bids: vec![BookLevel { price: "1.00".into(), amount: "1".into() }],
            asks: vec![BookLevel { price: "1.00".into(), amount: "1".into() }],
        };
        let crossed = OrderBook {
            bids: vec![BookLevel { price: "1.02".into(), amount: "1".into() }],
            asks: vec![BookLevel { price: "1.01".into(), amount: "1".into() }],
        };
        assert!(analyze(&locked).is_err());
        assert!(analyze(&crossed).is_err());
    }
}
