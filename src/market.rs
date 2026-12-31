use serde::{Deserialize, Serialize};
use std::{collections::HashSet, time::{Duration, SystemTime, UNIX_EPOCH}};

pub const USDC_ISSUER: &str = "GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN";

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
        Ok(Self {
            http,
            horizon_url: horizon_url.trim_end_matches('/').to_owned(),
        })
    }

    pub async fn xlm_usdc(&self) -> Result<MarketSnapshot, String> {
        let url = format!("{}/order_book", self.horizon_url);
        let response = self
            .http
            .get(&url)
            .query(&[
                ("selling_asset_type", "native"),
                ("buying_asset_type", "credit_alphanum4"),
                ("buying_asset_code", "USDC"),
                ("buying_asset_issuer", USDC_ISSUER),
                ("limit", "20"),
            ])
            .send()
            .await
            .map_err(|e| format!("Horizon request: {e}"))?;
        let latest_ledger = response
            .headers()
            .get("X-Ledger")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u32>().ok());
        let source = response.url().to_string();
        let book: OrderBook = response
            .error_for_status()
            .map_err(|e| format!("Horizon HTTP status: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Horizon response JSON: {e}"))?;
        let (best_bid, best_ask, bid_depth_xlm, ask_depth_xlm) = analyze(&book)?;
        let mid_price = match (best_bid, best_ask) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        };
        let spread_bps = match (best_bid, best_ask, mid_price) {
            (Some(bid), Some(ask), Some(mid)) if mid > 0.0 => Some((ask - bid) / mid * 10_000.0),
            _ => None,
        };
        let retrieved_at_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("System clock: {e}"))?
            .as_millis();
        let status = if best_bid.is_some() && best_ask.is_some() {
            "complete"
        } else {
            "partial"
        };
        Ok(MarketSnapshot {
            schema_version: "1.0",
            pair: "XLM/USDC",
            network: "stellar-mainnet",
            source,
            retrieved_at_unix_ms,
            latest_ledger,
            best_bid,
            best_ask,
            mid_price,
            spread_bps,
            bid_depth_xlm,
            ask_depth_xlm,
            bid_levels: book.bids.len(),
            ask_levels: book.asks.len(),
            status,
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
        let price = level
            .price
            .parse::<f64>()
            .map_err(|e| format!("Invalid order-book price: {e}"))?;
        let amount = level
            .amount
            .parse::<f64>()
            .map_err(|e| format!("Invalid order-book amount: {e}"))?;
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
    // Horizon bid amount is quoted in the counter asset (USDC); convert to base XLM.
    let bid_depth = bids.iter().map(|(price, amount)| amount / price).sum();
    // Horizon ask amount is already expressed in the base asset (XLM).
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
                BookLevel {
                    price: "0.99".into(),
                    amount: "10".into(),
                },
                BookLevel {
                    price: "1.00".into(),
                    amount: "20".into(),
                },
            ],
            asks: vec![
                BookLevel {
                    price: "1.02".into(),
                    amount: "5".into(),
                },
                BookLevel {
                    price: "1.01".into(),
                    amount: "7".into(),
                },
            ],
        };
        let (bid, ask, bid_depth, ask_depth) = analyze(&book).unwrap();
        assert_eq!(bid, Some(1.0));
        assert_eq!(ask, Some(1.01));
        assert!((bid_depth - (10.0 / 0.99 + 20.0)).abs() < 1e-9);
        assert_eq!(ask_depth, 12.0);
    }

    #[test]
    fn rejects_non_positive_prices_and_zero_amounts() {
        let invalid_price = OrderBook {
            bids: vec![BookLevel {
                price: "0".into(),
                amount: "1".into(),
            }],
            asks: vec![],
        };
        let zero_amount = OrderBook {
            bids: vec![BookLevel {
                price: "1".into(),
                amount: "0".into(),
            }],
            asks: vec![],
        };
        assert!(analyze(&invalid_price).is_err());
        assert!(analyze(&zero_amount).is_err());
    }

    #[test]
    fn rejects_locked_or_crossed_books() {
        let locked = OrderBook {
            bids: vec![BookLevel {
                price: "1.00".into(),
                amount: "1".into(),
            }],
            asks: vec![BookLevel {
                price: "1.00".into(),
                amount: "1".into(),
            }],
        };
        let crossed = OrderBook {
            bids: vec![BookLevel {
                price: "1.02".into(),
                amount: "1".into(),
            }],
            asks: vec![BookLevel {
                price: "1.01".into(),
                amount: "1".into(),
            }],
        };
        assert!(analyze(&locked).is_err());
        assert!(analyze(&crossed).is_err());
    }
}

#[derive(Debug, Deserialize)]
struct AggregationPage {
    #[serde(default)]
    _links: AggregationLinks,
    #[serde(default)]
    _embedded: AggregationEmbedded,
}
#[derive(Debug, Default, Deserialize)]
struct AggregationLinks {
    #[serde(default)]
    next: AggregationLink,
}
#[derive(Debug, Default, Deserialize)]
struct AggregationLink {
    #[serde(default)]
    href: String,
}
#[derive(Debug, Default, Deserialize)]
struct AggregationEmbedded {
    #[serde(default)]
    records: Vec<AggregationRecord>,
}

fn deserialize_horizon_timestamp<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Timestamp {
        Integer(i64),
        String(String),
    }

    match Timestamp::deserialize(deserializer)? {
        Timestamp::Integer(value) => Ok(value),
        Timestamp::String(value) => value.parse::<i64>().map_err(serde::de::Error::custom),
    }
}

#[derive(Debug, Deserialize)]
struct AggregationRecord {
    // Horizon has emitted this millisecond timestamp as both a JSON integer
    // and a decimal string. Accept both wire representations without
    // weakening validation of the timestamp value itself.
    #[serde(deserialize_with = "deserialize_horizon_timestamp")]
    timestamp: i64,
    #[serde(deserialize_with = "deserialize_horizon_timestamp")]
    trade_count: i64,
    base_volume: String,
    counter_volume: String,
    open: String,
    high: String,
    low: String,
    close: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Candle {
    pub pair: &'static str,
    pub resolution_ms: i64,
    pub bucket_start_ms: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub base_volume_xlm: f64,
    pub quote_volume_usdc: f64,
    pub trade_count: i64,
    pub source: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct CandleResolution {
    pub name: &'static str,
    pub millis: i64,
    pub max_window_ms: i64,
}

impl CandleResolution {
    pub fn parse(value: &str) -> Option<Self> {
        let day = 86_400_000_i64;
        match value {
            "1m" => Some(Self {
                name: "1m",
                millis: 60_000,
                max_window_ms: day,
            }),
            "5m" => Some(Self {
                name: "5m",
                millis: 300_000,
                max_window_ms: 6 * day,
            }),
            "15m" => Some(Self {
                name: "15m",
                millis: 900_000,
                max_window_ms: 20 * day,
            }),
            "1h" => Some(Self {
                name: "1h",
                millis: 3_600_000,
                max_window_ms: 80 * day,
            }),
            "1d" => Some(Self {
                name: "1d",
                millis: day,
                max_window_ms: 365 * day,
            }),
            "1w" => Some(Self {
                name: "1w",
                millis: 7 * day,
                max_window_ms: 365 * day,
            }),
            _ => None,
        }
    }
}

impl MarketClient {
    pub async fn trade_candles(
        &self,
        resolution: CandleResolution,
        start_ms: i64,
        end_ms: i64,
    ) -> Result<Vec<Candle>, String> {
        if start_ms < 0 || end_ms <= start_ms || end_ms - start_ms > resolution.max_window_ms {
            return Err("Invalid or excessive candle time range".into());
        }
        let query_start = start_ms.div_euclid(resolution.millis) * resolution.millis;
        let query_end = end_ms.div_euclid(resolution.millis) * resolution.millis;
        if query_end <= query_start {
            return Err("Candle range contains no completed aggregation interval".into());
        }
        let base = reqwest::Url::parse(&format!("{}/", self.horizon_url))
            .map_err(|e| format!("Invalid Horizon URL: {e}"))?;
        let mut url = base
            .join("trade_aggregations")
            .map_err(|e| format!("Invalid Horizon aggregation URL: {e}"))?;
        url.query_pairs_mut()
            .append_pair("base_asset_type", "native")
            .append_pair("counter_asset_type", "credit_alphanum4")
            .append_pair("counter_asset_code", "USDC")
            .append_pair("counter_asset_issuer", USDC_ISSUER)
            .append_pair("resolution", &resolution.millis.to_string())
            .append_pair("start_time", &query_start.to_string())
            .append_pair("end_time", &query_end.to_string())
            .append_pair("order", "asc")
            .append_pair("limit", "200");
        const PAGE_LIMIT: usize = 200;
        let mut candles = Vec::new();
        let mut visited_pages = HashSet::new();
        for page_index in 0..10 {
            let current_url = url.to_string();
            if !visited_pages.insert(current_url) {
                return Err("Horizon aggregation pagination repeated a page URL".into());
            }
            let response = self
                .http
                .get(url.clone())
                .send()
                .await
                .map_err(|e| format!("Horizon aggregation request: {e}"))?
                .error_for_status()
                .map_err(|e| format!("Horizon aggregation HTTP status: {e}"))?;
            let status = response.status();
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("unknown")
                .to_owned();
            let body = response
                .text()
                .await
                .map_err(|e| format!("Horizon aggregation body read: {e}"))?;
            let page: AggregationPage = serde_json::from_str(&body).map_err(|e| {
                let preview: String = body.chars().take(240).collect();
                format!(
                    "Horizon aggregation decode failed (HTTP {}, content-type {}): {}; body preview: {}",
                    status, content_type, e, preview
                )
            })?;
            // A short page marks the end of Horizon pagination even when its
            // response still contains a syntactically valid next link.
            let page_record_count = page._embedded.records.len();
            for row in page._embedded.records {
                let parse = |v: &str, field: &str| -> Result<f64, String> {
                    let n = v
                        .parse::<f64>()
                        .map_err(|e| format!("Invalid {field}: {e}"))?;
                    if !n.is_finite() {
                        return Err(format!("Non-finite {field}"));
                    }
                    Ok(n)
                };
                let open = parse(&row.open, "open")?;
                let high = parse(&row.high, "high")?;
                let low = parse(&row.low, "low")?;
                let close = parse(&row.close, "close")?;
                let base_volume = parse(&row.base_volume, "base_volume")?;
                let quote_volume = parse(&row.counter_volume, "counter_volume")?;
                if row.timestamp < query_start
                    || row.timestamp >= query_end
                    || row.timestamp % resolution.millis != 0
                    || row.trade_count < 1
                    || base_volume <= 0.0
                    || quote_volume < 0.0
                    || low <= 0.0
                    || high < low
                    || open < low
                    || open > high
                    || close < low
                    || close > high
                {
                    return Err("Invalid Horizon candle record".into());
                }
                candles.push(Candle {
                    pair: "XLM/USDC",
                    resolution_ms: resolution.millis,
                    bucket_start_ms: row.timestamp,
                    open,
                    high,
                    low,
                    close,
                    base_volume_xlm: base_volume,
                    quote_volume_usdc: quote_volume,
                    trade_count: row.trade_count,
                    source: "stellar_horizon_trade_aggregations",
                });
                if candles.len() > 2_000 {
                    return Err("Aggregation query exceeded the 2,000-record safety cap".into());
                }
            }
            if page_record_count < PAGE_LIMIT || page._links.next.href.is_empty() {
                break;
            }
            if page_index == 9 {
                return Err("Aggregation query exceeded the 10-page safety cap".into());
            }
            let next = reqwest::Url::parse(&page._links.next.href)
                .map_err(|e| format!("Invalid Horizon next link: {e}"))?;
            if next.host_str() != base.host_str() || next.scheme() != base.scheme() {
                return Err("Horizon pagination link changed origin".into());
            }
            url = next;
        }
        Ok(candles)
    }
}

#[cfg(test)]
mod candle_tests {
    use super::*;
    #[test]
    fn decodes_horizon_timestamps_as_json_integers_or_decimal_strings() {
        let numeric: AggregationRecord = serde_json::from_str(
            r#"{"timestamp":1798426800000,"trade_count":1,"base_volume":"2","counter_volume":"3","open":"1","high":"1","low":"1","close":"1"}"#,
        )
        .unwrap();
        let string: AggregationRecord = serde_json::from_str(
            r#"{"timestamp":"1798426800000","trade_count":1,"base_volume":"2","counter_volume":"3","open":"1","high":"1","low":"1","close":"1"}"#,
        )
        .unwrap();

        assert_eq!(numeric.timestamp, 1_798_426_800_000);
        assert_eq!(string.timestamp, numeric.timestamp);
    }

    #[test]
    fn rejects_non_numeric_horizon_timestamp_strings() {
        let result = serde_json::from_str::<AggregationRecord>(
            r#"{"timestamp":"not-a-timestamp","trade_count":1,"base_volume":"2","counter_volume":"3","open":"1","high":"1","low":"1","close":"1"}"#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn supports_only_bounded_horizon_resolutions() {
        assert_eq!(CandleResolution::parse("1m").unwrap().millis, 60_000);
        assert_eq!(CandleResolution::parse("5m").unwrap().millis, 300_000);
        assert_eq!(CandleResolution::parse("15m").unwrap().millis, 900_000);
        assert_eq!(CandleResolution::parse("1h").unwrap().millis, 3_600_000);
        assert_eq!(CandleResolution::parse("1d").unwrap().millis, 86_400_000);
        assert_eq!(CandleResolution::parse("1w").unwrap().millis, 604_800_000);
        assert!(CandleResolution::parse("30s").is_none());
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StellarAsset {
    pub asset_type: String,
    #[serde(default)]
    pub asset_code: String,
    #[serde(default)]
    pub asset_issuer: String,
    pub paging_token: String,
    #[serde(default)]
    pub num_claimable_balances: i64,
    #[serde(default)]
    pub num_contracts: i64,
    #[serde(default)]
    pub num_liquidity_pools: i64,
    #[serde(default)]
    pub claimable_balances_amount: Option<String>,
    #[serde(default)]
    pub contracts_amount: Option<String>,
    #[serde(default)]
    pub liquidity_pools_amount: Option<String>,
    #[serde(default)]
    pub accounts: serde_json::Value,
    #[serde(default)]
    pub balances: serde_json::Value,
    #[serde(default)]
    pub flags: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct AssetPageResponse {
    #[serde(default)]
    _links: AggregationLinks,
    #[serde(default)]
    _embedded: AssetPageEmbedded,
}
#[derive(Debug, Default, Deserialize)]
struct AssetPageEmbedded {
    #[serde(default)]
    records: Vec<StellarAsset>,
}

#[derive(Debug, Serialize)]
pub struct AssetPage {
    pub assets: Vec<StellarAsset>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl MarketClient {
    pub async fn asset_page(&self, cursor: Option<&str>, limit: u32) -> Result<AssetPage, String> {
        if !(1..=200).contains(&limit) {
            return Err("Asset page limit must be between 1 and 200".into());
        }
        let base = reqwest::Url::parse(&format!("{}/", self.horizon_url))
            .map_err(|e| format!("Invalid Horizon URL: {e}"))?;
        let mut url = base
            .join("assets")
            .map_err(|e| format!("Invalid Horizon assets URL: {e}"))?;
        {
            let mut query = url.query_pairs_mut();
            query
                .append_pair("order", "asc")
                .append_pair("limit", &limit.to_string());
            if let Some(cursor) = cursor {
                query.append_pair("cursor", cursor);
            }
        }
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Horizon assets request: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Horizon assets HTTP status: {e}"))?;
        let page: AssetPageResponse = response
            .json()
            .await
            .map_err(|e| format!("Horizon assets JSON: {e}"))?;
        let has_more = !page._links.next.href.is_empty();
        let assets = page._embedded.records;
        for asset in &assets {
            if asset.paging_token.is_empty()
                || !matches!(
                    asset.asset_type.as_str(),
                    "credit_alphanum4" | "credit_alphanum12"
                )
                || asset.asset_code.is_empty()
                || asset.asset_issuer.len() != 56
                || asset.num_claimable_balances < 0
                || asset.num_contracts < 0
                || asset.num_liquidity_pools < 0
            {
                return Err("Invalid Stellar asset metadata record".into());
            }
        }
        let next_cursor = assets.last().map(|asset| asset.paging_token.clone());
        if has_more && next_cursor.is_none() {
            return Err(
                "Horizon assets page advertises more records but returned no cursor".into(),
            );
        }
        Ok(AssetPage {
            assets,
            next_cursor,
            has_more,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketFeatures {
    pub schema_version: &'static str,
    pub pair: &'static str,
    pub resolution: &'static str,
    pub observations: usize,
    pub first_bucket_ms: i64,
    pub last_bucket_ms: i64,
    pub first_close: f64,
    pub last_close: f64,
    pub cumulative_return_pct: f64,
    pub realized_volatility_pct: f64,
    pub max_drawdown_pct: f64,
    pub mean_intrabar_range_pct: f64,
    pub base_volume_xlm: f64,
    pub quote_volume_usdc: f64,
    pub trade_count: i64,
    pub freshness_age_ms: i64,
}

impl MarketFeatures {
    pub fn derive(
        candles: &[Candle],
        resolution: CandleResolution,
        now_ms: i64,
    ) -> Result<Self, String> {
        if candles.len() < 2 {
            return Err("At least two stored candles are required".into());
        }
        let first = candles.first().ok_or("Missing first candle")?;
        let last = candles.last().ok_or("Missing last candle")?;
        if candles.iter().any(|c| {
            c.resolution_ms != resolution.millis
                || c.pair != "XLM/USDC"
                || !c.close.is_finite()
                || c.close <= 0.0
                || !c.high.is_finite()
                || !c.low.is_finite()
                || c.high < c.low
        }) {
            return Err("Invalid or mixed candle series".into());
        }
        let mut sum_squared_log_returns = 0.0_f64;
        let mut peak = first.close;
        let mut max_drawdown = 0.0_f64;
        let mut range_sum = 0.0_f64;
        let mut base_volume = 0.0_f64;
        let mut quote_volume = 0.0_f64;
        let mut trade_count = 0_i64;
        for (index, candle) in candles.iter().enumerate() {
            if index > 0 {
                let previous = candles[index - 1].close;
                let log_return = (candle.close / previous).ln();
                if !log_return.is_finite() {
                    return Err("Invalid candle return".into());
                }
                sum_squared_log_returns += log_return * log_return;
            }
            peak = peak.max(candle.close);
            max_drawdown = max_drawdown.max((peak - candle.close) / peak);
            range_sum += (candle.high - candle.low) / candle.close;
            base_volume += candle.base_volume_xlm;
            quote_volume += candle.quote_volume_usdc;
            trade_count += candle.trade_count;
        }
        let cumulative_return_pct = (last.close / first.close - 1.0) * 100.0;
        let realized_volatility_pct = sum_squared_log_returns.sqrt() * 100.0;
        let max_drawdown_pct = max_drawdown * 100.0;
        let mean_intrabar_range_pct = range_sum / candles.len() as f64 * 100.0;
        if !cumulative_return_pct.is_finite()
            || !realized_volatility_pct.is_finite()
            || !max_drawdown_pct.is_finite()
            || !mean_intrabar_range_pct.is_finite()
            || !base_volume.is_finite()
            || !quote_volume.is_finite()
        {
            return Err("Non-finite derived market feature".into());
        }
        Ok(Self {
            schema_version: "1.0",
            pair: "XLM/USDC",
            resolution: resolution.name,
            observations: candles.len(),
            first_bucket_ms: first.bucket_start_ms,
            last_bucket_ms: last.bucket_start_ms,
            first_close: first.close,
            last_close: last.close,
            cumulative_return_pct,
            realized_volatility_pct,
            max_drawdown_pct,
            mean_intrabar_range_pct,
            base_volume_xlm: base_volume,
            quote_volume_usdc: quote_volume,
            trade_count,
            freshness_age_ms: now_ms.saturating_sub(last.bucket_start_ms),
        })
    }
}
#[cfg(test)]
mod feature_tests {
    use super::*;
    #[test]
    fn derives_return_volatility_and_drawdown_from_ordered_candles() {
        let resolution = CandleResolution::parse("1h").unwrap();
        let candle = |time, close| Candle {
            pair: "XLM/USDC",
            resolution_ms: resolution.millis,
            bucket_start_ms: time,
            open: close,
            high: close * 1.01,
            low: close * 0.99,
            close,
            base_volume_xlm: 10.0,
            quote_volume_usdc: close * 10.0,
            trade_count: 2,
            source: "stellar_horizon_trade_aggregations",
        };
        let rows = vec![candle(1_000, 10.0), candle(2_000, 12.0), candle(3_000, 9.0)];
        let features = MarketFeatures::derive(&rows, resolution, 4_000).unwrap();
        assert_eq!(features.observations, 3);
        assert!((features.cumulative_return_pct + 10.0).abs() < 1e-9);
        assert!((features.max_drawdown_pct - 25.0).abs() < 1e-9);
        assert!(features.realized_volatility_pct > 0.0);
        assert_eq!(features.trade_count, 6);
    }
}

#[derive(Debug, Deserialize)]
struct HorizonAccount {
    id: String,
    sequence: String,
    #[serde(default)]
    subentry_count: u32,
    #[serde(default)]
    balances: Vec<HorizonBalance>,
    #[serde(default)]
    last_modified_ledger: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct HorizonBalance {
    asset_type: String,
    balance: String,
    #[serde(default)]
    buying_liabilities: String,
    #[serde(default)]
    selling_liabilities: String,
    #[serde(default)]
    asset_code: Option<String>,
    #[serde(default)]
    asset_issuer: Option<String>,
    #[serde(default)]
    is_authorized: Option<bool>,
    #[serde(default)]
    is_authorized_to_maintain_liabilities: Option<bool>,
    #[serde(default)]
    is_clawback_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WalletBalance {
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
    pub balance: String,
    pub buying_liabilities: String,
    pub selling_liabilities: String,
    pub is_authorized: Option<bool>,
    pub is_authorized_to_maintain_liabilities: Option<bool>,
    pub is_clawback_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WalletSnapshot {
    pub account_id: String,
    pub sequence: String,
    pub subentry_count: u32,
    pub last_modified_ledger: Option<u32>,
    pub balances: Vec<WalletBalance>,
    pub retrieved_at_unix_ms: u128,
    pub network: &'static str,
    pub authority: &'static str,
}

impl MarketClient {
    pub async fn account_snapshot(&self, account_id: &str) -> Result<WalletSnapshot, String> {
        if account_id.len() != 56
            || !account_id.starts_with('G')
            || !account_id
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err("Invalid Stellar public account ID".into());
        }
        let url = format!("{}/accounts/{}", self.horizon_url, account_id);
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Horizon account request: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Horizon account HTTP status: {e}"))?;
        let account: HorizonAccount = response
            .json()
            .await
            .map_err(|e| format!("Horizon account JSON: {e}"))?;
        if account.id != account_id {
            return Err("Horizon account response ID mismatch".into());
        }
        let mut balances = Vec::with_capacity(account.balances.len());
        for balance in account.balances {
            let amount = balance
                .balance
                .parse::<f64>()
                .map_err(|e| format!("Invalid account balance: {e}"))?;
            let buying = balance
                .buying_liabilities
                .parse::<f64>()
                .map_err(|e| format!("Invalid buying liabilities: {e}"))?;
            let selling = balance
                .selling_liabilities
                .parse::<f64>()
                .map_err(|e| format!("Invalid selling liabilities: {e}"))?;
            if !amount.is_finite()
                || amount < 0.0
                || !buying.is_finite()
                || buying < 0.0
                || !selling.is_finite()
                || selling < 0.0
            {
                return Err("Invalid account balance or liabilities".into());
            }
            balances.push(WalletBalance {
                asset_type: balance.asset_type,
                asset_code: balance.asset_code,
                asset_issuer: balance.asset_issuer,
                balance: balance.balance,
                buying_liabilities: balance.buying_liabilities,
                selling_liabilities: balance.selling_liabilities,
                is_authorized: balance.is_authorized,
                is_authorized_to_maintain_liabilities: balance
                    .is_authorized_to_maintain_liabilities,
                is_clawback_enabled: balance.is_clawback_enabled,
            });
        }
        let retrieved_at_unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("System clock: {e}"))?
            .as_millis();
        Ok(WalletSnapshot {
            account_id: account.id,
            sequence: account.sequence,
            subentry_count: account.subentry_count,
            last_modified_ledger: account.last_modified_ledger,
            balances,
            retrieved_at_unix_ms,
            network: "stellar-mainnet",
            authority: "public_read_only_no_signing",
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StellarOperation {
    pub paging_token: String,
    pub id: String,
    pub operation_type: String,
    pub created_at: Option<String>,
    pub transaction_hash: Option<String>,
    pub successful: Option<bool>,
    pub source_account: Option<String>,
    pub details: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct OperationPageResponse {
    #[serde(default)]
    _links: AggregationLinks,
    #[serde(default)]
    _embedded: OperationPageEmbedded,
}
#[derive(Debug, Default, Deserialize)]
struct OperationPageEmbedded {
    #[serde(default)]
    records: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct OperationPage {
    pub records: Vec<StellarOperation>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl MarketClient {
    pub async fn operations_page(
        &self,
        cursor: Option<&str>,
        order: &str,
        limit: u32,
    ) -> Result<OperationPage, String> {
        if !(1..=200).contains(&limit) || !matches!(order, "asc" | "desc") {
            return Err("Invalid Horizon operations pagination arguments".into());
        }
        let base = reqwest::Url::parse(&format!("{}/", self.horizon_url))
            .map_err(|e| format!("Invalid Horizon URL: {e}"))?;
        let mut url = base
            .join("operations")
            .map_err(|e| format!("Invalid Horizon operations URL: {e}"))?;
        {
            let mut query = url.query_pairs_mut();
            query
                .append_pair("order", order)
                .append_pair("limit", &limit.to_string())
                .append_pair("include_failed", "false");
            if let Some(cursor) = cursor {
                query.append_pair("cursor", cursor);
            }
        }
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Horizon operations request: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Horizon operations HTTP status: {e}"))?;
        let page: OperationPageResponse = response
            .json()
            .await
            .map_err(|e| format!("Horizon operations JSON: {e}"))?;
        let has_more = !page._links.next.href.is_empty();
        let mut records = Vec::with_capacity(page._embedded.records.len());
        for raw in page._embedded.records {
            let string_field =
                |name: &str| raw.get(name).and_then(|v| v.as_str()).map(str::to_owned);
            let paging_token = string_field("paging_token")
                .filter(|v| !v.is_empty())
                .ok_or_else(|| "Horizon operation is missing paging_token".to_owned())?;
            let id = string_field("id").unwrap_or_else(|| paging_token.clone());
            let operation_type = string_field("type")
                .ok_or_else(|| "Horizon operation is missing type".to_owned())?;
            let mut details = serde_json::Map::new();
            for key in [
                "amount",
                "asset_type",
                "asset_code",
                "asset_issuer",
                "selling_asset_type",
                "selling_asset_code",
                "selling_asset_issuer",
                "buying_asset_type",
                "buying_asset_code",
                "buying_asset_issuer",
                "source_asset_type",
                "source_asset_code",
                "source_asset_issuer",
                "destination_asset_type",
                "destination_asset_code",
                "destination_asset_issuer",
                "from",
                "to",
                "destination",
                "price",
                "price_r",
                "offer_id",
                "liquidity_pool_id",
                "reserve_a",
                "reserve_b",
                "claimants",
                "balance_id",
                "starting_balance",
                "funder",
                "account",
                "into",
                "path",
                "trustor",
                "trustee",
                "authorize",
                "authorize_to_maintain_liabilities",
                "trustline_flags",
                "liquidity_pool_fee_bp",
            ] {
                if let Some(value) = raw.get(key) {
                    details.insert(key.to_owned(), value.clone());
                }
            }
            records.push(StellarOperation {
                paging_token,
                id,
                operation_type,
                created_at: string_field("created_at"),
                transaction_hash: string_field("transaction_hash"),
                successful: raw.get("transaction_successful").and_then(|v| v.as_bool()),
                source_account: string_field("source_account"),
                details: serde_json::Value::Object(details),
            });
        }
        let next_cursor = records.last().map(|record| record.paging_token.clone());
        if has_more && next_cursor.is_none() {
            return Err(
                "Horizon operations page advertises more records but returned no cursor".into(),
            );
        }
        Ok(OperationPage {
            records,
            next_cursor,
            has_more,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StellarLiquidityPool {
    pub pool_id: String,
    pub paging_token: String,
    pub fee_bp: Option<u32>,
    pub total_trustlines: Option<u64>,
    pub total_shares: Option<String>,
    pub reserves: serde_json::Value,
    pub last_modified_ledger: Option<u32>,
    pub last_modified_time: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LiquidityPoolPageResponse {
    #[serde(default)]
    _links: AggregationLinks,
    #[serde(default)]
    _embedded: LiquidityPoolPageEmbedded,
}
#[derive(Debug, Default, Deserialize)]
struct LiquidityPoolPageEmbedded {
    #[serde(default)]
    records: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct LiquidityPoolPage {
    pub pools: Vec<StellarLiquidityPool>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl MarketClient {
    pub async fn liquidity_pool_page(
        &self,
        cursor: Option<&str>,
        limit: u32,
    ) -> Result<LiquidityPoolPage, String> {
        if !(1..=200).contains(&limit) {
            return Err("Liquidity pool page limit must be between 1 and 200".into());
        }
        let base = reqwest::Url::parse(&format!("{}/", self.horizon_url))
            .map_err(|e| format!("Invalid Horizon URL: {e}"))?;
        let mut url = base
            .join("liquidity_pools")
            .map_err(|e| format!("Invalid Horizon liquidity-pools URL: {e}"))?;
        {
            let mut query = url.query_pairs_mut();
            query
                .append_pair("order", "asc")
                .append_pair("limit", &limit.to_string());
            if let Some(cursor) = cursor {
                query.append_pair("cursor", cursor);
            }
        }
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Horizon liquidity-pools request: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Horizon liquidity-pools HTTP status: {e}"))?;
        let page: LiquidityPoolPageResponse = response
            .json()
            .await
            .map_err(|e| format!("Horizon liquidity-pools JSON: {e}"))?;
        let has_more = !page._links.next.href.is_empty();
        let mut pools = Vec::with_capacity(page._embedded.records.len());
        for raw in page._embedded.records {
            let string_field =
                |name: &str| raw.get(name).and_then(|v| v.as_str()).map(str::to_owned);
            let pool_id = string_field("id")
                .filter(|v| !v.is_empty())
                .ok_or_else(|| "Horizon liquidity pool is missing id".to_owned())?;
            let paging_token = string_field("paging_token").unwrap_or_else(|| pool_id.clone());
            let fee_bp = raw
                .get("fee_bp")
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok());
            let total_trustlines = raw.get("total_trustlines").and_then(|v| v.as_u64());
            let total_shares = string_field("total_shares");
            let reserves = raw
                .get("reserves")
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            let last_modified_ledger = raw
                .get("last_modified_ledger")
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok());
            let last_modified_time = string_field("last_modified_time");
            pools.push(StellarLiquidityPool {
                pool_id,
                paging_token,
                fee_bp,
                total_trustlines,
                total_shares,
                reserves,
                last_modified_ledger,
                last_modified_time,
            });
        }
        let next_cursor = pools.last().map(|pool| pool.paging_token.clone());
        if has_more && next_cursor.is_none() {
            return Err("Horizon liquidity-pools page has more records but no cursor".into());
        }
        Ok(LiquidityPoolPage {
            pools,
            next_cursor,
            has_more,
        })
    }
}
