use serde::{Deserialize, Serialize};
use std::time::Duration;

const USDC_ISSUER: &str = "GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN";
const MAX_BOOK_LEVELS: u32 = 50;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AssetInput {
    /// Omit code and issuer for native XLM. Credit assets require both.
    pub code: Option<String>,
    pub issuer: Option<String>,
}

impl AssetInput {
    fn validate(&self) -> Result<(), String> {
        match (&self.code, &self.issuer) {
            (None, None) => Ok(()),
            (Some(code), Some(issuer))
                if !code.trim().is_empty()
                    && code.len() <= 12
                    && code.bytes().all(|b| b.is_ascii_alphanumeric())
                    && issuer.len() == 56
                    && issuer.starts_with('G')
                    && issuer
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) =>
            {
                Ok(())
            }
            _ => Err("invalid_asset_identifier".into()),
        }
    }

    fn is_usdc(&self) -> bool {
        self.code.as_deref() == Some("USDC") && self.issuer.as_deref() == Some(USDC_ISSUER)
    }

    fn query_pairs(&self, prefix: &str, pairs: &mut Vec<(String, String)>) {
        if let (Some(code), Some(issuer)) = (&self.code, &self.issuer) {
            pairs.push((
                format!("{prefix}_asset_type"),
                if code.len() <= 4 {
                    "credit_alphanum4"
                } else {
                    "credit_alphanum12"
                }
                .into(),
            ));
            pairs.push((format!("{prefix}_asset_code"), code.clone()));
            pairs.push((format!("{prefix}_asset_issuer"), issuer.clone()));
        } else {
            pairs.push((format!("{prefix}_asset_type"), "native".into()));
        }
    }

    fn label(&self) -> String {
        match (&self.code, &self.issuer) {
            (Some(code), Some(issuer)) => format!("{code}:{issuer}"),
            _ => "native:XLM".into(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct OrderBook {
    #[serde(default)]
    bids: Vec<BookLevel>,
}
#[derive(Debug, Deserialize)]
struct BookLevel {
    price: String,
    amount: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegQuote {
    pub selling_asset: String,
    pub buying_asset: String,
    pub input_amount: f64,
    pub output_amount: f64,
    pub levels_consumed: usize,
    pub best_bid_price: f64,
    pub worst_fill_price: f64,
    pub depth_complete: bool,
    pub ledger: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveCycleQuote {
    pub schema_version: &'static str,
    pub network: &'static str,
    pub source: &'static str,
    pub quoted_at_ms: i64,
    pub cycle_id: String,
    pub input_usdc: f64,
    pub leg1: LegQuote,
    pub leg2: LegQuote,
    pub leg3: LegQuote,
    pub output_usdc: f64,
    pub gross_profit_usdc: f64,
    pub complete: bool,
    pub ledger_consistency: bool,
    pub authority: &'static str,
}

#[derive(Clone)]
pub struct LiveQuoteCollector {
    http: reqwest::Client,
    horizon_url: String,
}

impl LiveQuoteCollector {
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

    async fn quote_exact_input(
        &self,
        selling: &AssetInput,
        buying: &AssetInput,
        input: f64,
    ) -> Result<LegQuote, String> {
        if !input.is_finite() || input <= 0.0 {
            return Err("invalid_leg_input".into());
        }
        let base = reqwest::Url::parse(&format!("{}/", self.horizon_url))
            .map_err(|e| format!("invalid Horizon URL: {e}"))?;
        let mut url = base
            .join("order_book")
            .map_err(|e| format!("invalid order book URL: {e}"))?;
        let mut pairs = Vec::new();
        selling.query_pairs("selling", &mut pairs);
        buying.query_pairs("buying", &mut pairs);
        pairs.push(("limit".into(), MAX_BOOK_LEVELS.to_string()));
        url.query_pairs_mut()
            .extend_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let response = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Horizon order book request: {e}"))?;
        let ledger = response
            .headers()
            .get("X-Ledger")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u32>().ok());
        let book: OrderBook = response
            .error_for_status()
            .map_err(|e| format!("Horizon order book HTTP status: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Horizon order book JSON: {e}"))?;

        let mut levels = Vec::with_capacity(book.bids.len());
        for level in book.bids {
            let price = level
                .price
                .parse::<f64>()
                .map_err(|_| "invalid_order_book_price")?;
            let counter_amount = level
                .amount
                .parse::<f64>()
                .map_err(|_| "invalid_order_book_amount")?;
            if !price.is_finite()
                || price <= 0.0
                || !counter_amount.is_finite()
                || counter_amount <= 0.0
            {
                return Err("invalid_order_book_level".into());
            }
            levels.push((price, counter_amount / price, counter_amount));
        }
        levels.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best_bid = levels.first().map(|x| x.0).ok_or("empty_bid_book")?;
        let mut remaining = input;
        let mut output = 0.0;
        let mut consumed = 0usize;
        let mut worst = best_bid;
        for (price, base_capacity, counter_capacity) in levels {
            if remaining <= input * 1e-12 {
                break;
            }
            let take_base = remaining.min(base_capacity);
            let take_counter = take_base * price;
            if take_counter > counter_capacity * (1.0 + 1e-9) {
                return Err("inconsistent_order_book_level".into());
            }
            output += take_counter;
            remaining -= take_base;
            consumed += 1;
            worst = price;
        }
        let complete = remaining <= input.max(1.0) * 1e-9;
        Ok(LegQuote {
            selling_asset: selling.label(),
            buying_asset: buying.label(),
            input_amount: input,
            output_amount: output,
            levels_consumed: consumed,
            best_bid_price: best_bid,
            worst_fill_price: worst,
            depth_complete: complete,
            ledger,
        })
    }

    pub async fn triangular_cycle(
        &self,
        asset_a: &AssetInput,
        asset_b: &AssetInput,
        input_usdc: f64,
    ) -> Result<LiveCycleQuote, String> {
        asset_a.validate()?;
        asset_b.validate()?;
        let usdc = AssetInput {
            code: Some("USDC".into()),
            issuer: Some(USDC_ISSUER.into()),
        };
        if asset_a.is_usdc() || asset_b.is_usdc() || asset_a.label() == asset_b.label() {
            return Err("cycle_assets_must_be_distinct_from_usdc_and_each_other".into());
        }
        if !input_usdc.is_finite() || input_usdc <= 0.0 || input_usdc > 100.0 {
            return Err("input_exceeds_100_usdc_paper_limit".into());
        }
        let leg1 = self.quote_exact_input(&usdc, asset_a, input_usdc).await?;
        if !leg1.depth_complete {
            return Err("leg1_insufficient_depth".into());
        }
        let leg2 = self
            .quote_exact_input(asset_a, asset_b, leg1.output_amount)
            .await?;
        if !leg2.depth_complete {
            return Err("leg2_insufficient_depth".into());
        }
        let leg3 = self
            .quote_exact_input(asset_b, &usdc, leg2.output_amount)
            .await?;
        if !leg3.depth_complete {
            return Err("leg3_insufficient_depth".into());
        }
        let ledgers = [leg1.ledger, leg2.ledger, leg3.ledger];
        let ledger_consistency = ledgers.iter().all(Option::is_some)
            && ledgers.iter().flatten().max() == ledgers.iter().flatten().min();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| format!("system clock: {e}"))?
            .as_millis() as i64;
        let output_usdc = leg3.output_amount;
        Ok(LiveCycleQuote {
            schema_version: "1.0",
            network: "stellar-mainnet",
            source: "stellar_horizon_order_book",
            quoted_at_ms: now,
            cycle_id: format!("{}>{}>{}>USDC", asset_a.label(), asset_b.label(), now),
            input_usdc,
            gross_profit_usdc: output_usdc - input_usdc,
            leg1,
            leg2,
            leg3,
            output_usdc,
            complete: true,
            ledger_consistency,
            authority: "read_only_quote_no_signing_no_submission",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asset_identifiers_require_code_and_issuer_together() {
        assert!(
            AssetInput {
                code: None,
                issuer: None
            }
            .validate()
            .is_ok()
        );
        assert!(
            AssetInput {
                code: Some("USDC".into()),
                issuer: Some(USDC_ISSUER.into())
            }
            .validate()
            .is_ok()
        );
        assert!(
            AssetInput {
                code: Some("USDC".into()),
                issuer: None
            }
            .validate()
            .is_err()
        );
        assert!(
            AssetInput {
                code: Some("".into()),
                issuer: Some(USDC_ISSUER.into())
            }
            .validate()
            .is_err()
        );
    }
}
