use crate::market::USDC_ISSUER;
use crate::risk::RiskPolicy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AssetDescriptor {
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionIntent {
    pub schema_version: String,
    pub intent_id: String,
    pub network: String,
    pub source_account: String,
    pub operation: String,
    pub selling_asset: AssetDescriptor,
    pub buying_asset: AssetDescriptor,
    pub amount_xlm: String,
    pub price_usdc_per_xlm: String,
    pub offer_id: u64,
    pub max_fee_stroops: u32,
    pub min_time_s: i64,
    pub max_time_s: i64,
    pub expires_at_unix_ms: i64,
    pub strategy_version: String,
    pub risk_policy_version: String,
    pub evidence_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IntentValidation {
    pub intent_id: String,
    pub valid_for_signer_review: bool,
    pub can_sign: bool,
    pub notional_usdc: Option<f64>,
    pub price_deviation_bps: Option<f64>,
    pub violations: Vec<&'static str>,
    pub execution_authority: &'static str,
}

fn is_native(asset: &AssetDescriptor) -> bool {
    asset.asset_type == "native" && asset.asset_code.is_none() && asset.asset_issuer.is_none()
}

fn is_usdc(asset: &AssetDescriptor) -> bool {
    asset.asset_type == "credit_alphanum4"
        && asset.asset_code.as_deref() == Some("USDC")
        && asset.asset_issuer.as_deref() == Some(USDC_ISSUER)
}

pub fn validate_intent(
    intent: &TransactionIntent,
    expected_source: &str,
    mid_price: f64,
    now_unix_ms: i64,
    policy: &RiskPolicy,
) -> IntentValidation {
    let mut violations = Vec::new();
    if intent.schema_version != "1.0" {
        violations.push("unsupported_schema_version");
    }
    if intent.intent_id.is_empty() || intent.intent_id.len() > 128 {
        violations.push("invalid_intent_id");
    }
    if intent.network != "mainnet" {
        violations.push("wrong_network");
    }
    if intent.source_account != expected_source {
        violations.push("wrong_source_account");
    }
    if intent.risk_policy_version != policy.policy_version {
        violations.push("risk_policy_version_mismatch");
    }
    if intent.strategy_version.is_empty() || intent.strategy_version.len() > 64 {
        violations.push("invalid_strategy_version");
    }
    if intent.offer_id != 0 {
        violations.push("only_new_offers_are_allowed");
    }
    if intent.max_fee_stroops == 0 || intent.max_fee_stroops > 10_000 {
        violations.push("fee_limit_exceeded");
    }
    if intent.evidence_ids.is_empty()
        || intent.evidence_ids.len() > 50
        || intent.evidence_ids.iter().any(|id| *id <= 0)
    {
        violations.push("missing_or_invalid_evidence_ids");
    }
    let now_s = now_unix_ms.div_euclid(1_000);
    if intent.min_time_s < 0
        || intent.min_time_s > now_s
        || intent.max_time_s <= now_s
        || intent.max_time_s - now_s > 120
    {
        violations.push("invalid_transaction_time_bounds");
    }
    if intent.expires_at_unix_ms <= now_unix_ms || intent.expires_at_unix_ms - now_unix_ms > 60_000
    {
        violations.push("intent_expired_or_expiry_too_far");
    }
    let pair_valid = match intent.operation.as_str() {
        "manage_sell_offer" => is_native(&intent.selling_asset) && is_usdc(&intent.buying_asset),
        "manage_buy_offer" => is_usdc(&intent.selling_asset) && is_native(&intent.buying_asset),
        _ => false,
    };
    if !pair_valid {
        violations.push("unsupported_operation_or_asset_pair");
    }
    let amount = intent
        .amount_xlm
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0);
    let price = intent
        .price_usdc_per_xlm
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0);
    if amount.is_none() {
        violations.push("invalid_xlm_amount");
    }
    if price.is_none() {
        violations.push("invalid_limit_price");
    }
    if !mid_price.is_finite() || mid_price <= 0.0 {
        violations.push("invalid_reference_market_price");
    }
    let notional = amount
        .zip(price)
        .map(|(amount, price)| amount * price)
        .filter(|v| v.is_finite());
    if amount.is_some() && price.is_some() && notional.is_none() {
        violations.push("notional_overflow");
    }
    if notional.is_some_and(|v| v > policy.max_order_notional_usdc) {
        violations.push("order_notional_limit");
    }
    let deviation = price.map(|p| (p / mid_price - 1.0).abs() * 10_000.0);
    if deviation.is_some_and(|v| v > policy.max_slippage_bps) {
        violations.push("limit_price_deviation_exceeded");
    }
    IntentValidation {
        intent_id: intent.intent_id.clone(),
        valid_for_signer_review: violations.is_empty(),
        can_sign: false,
        notional_usdc: notional,
        price_deviation_bps: deviation,
        violations,
        execution_authority: "none; validation only; signer not implemented",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn safe_intent(now: i64) -> TransactionIntent {
        TransactionIntent {
            schema_version: "1.0".into(),
            intent_id: "intent-0001".into(),
            network: "mainnet".into(),
            source_account: "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF".into(),
            operation: "manage_sell_offer".into(),
            selling_asset: AssetDescriptor {
                asset_type: "native".into(),
                asset_code: None,
                asset_issuer: None,
            },
            buying_asset: AssetDescriptor {
                asset_type: "credit_alphanum4".into(),
                asset_code: Some("USDC".into()),
                asset_issuer: Some(USDC_ISSUER.into()),
            },
            amount_xlm: "10".into(),
            price_usdc_per_xlm: "1.00".into(),
            offer_id: 0,
            max_fee_stroops: 1_000,
            min_time_s: now / 1_000 - 1,
            max_time_s: now / 1_000 + 60,
            expires_at_unix_ms: now + 30_000,
            strategy_version: "sma-0.1.0".into(),
            risk_policy_version: "0.1.0".into(),
            evidence_ids: vec![1, 2],
        }
    }

    #[test]
    fn validates_a_bounded_xlm_usdc_offer_without_authorizing_signing() {
        let now = 1_800_000_000_000_i64;
        let intent = safe_intent(now);
        let result = validate_intent(
            &intent,
            &intent.source_account,
            1.0,
            now,
            &RiskPolicy::default(),
        );
        assert!(result.valid_for_signer_review);
        assert!(!result.can_sign);
        assert_eq!(result.notional_usdc, Some(10.0));
    }

    #[test]
    fn rejects_wrong_network_issuer_price_fee_and_source() {
        let now = 1_800_000_000_000_i64;
        let mut intent = safe_intent(now);
        intent.network = "testnet".into();
        intent.buying_asset.asset_issuer =
            Some("GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF".into());
        intent.price_usdc_per_xlm = "1.02".into();
        intent.max_fee_stroops = 20_000;
        let result = validate_intent(&intent, "GOTHER", 1.0, now, &RiskPolicy::default());
        assert!(!result.valid_for_signer_review);
        assert!(result.violations.contains(&"wrong_network"));
        assert!(result.violations.contains(&"wrong_source_account"));
        assert!(
            result
                .violations
                .contains(&"unsupported_operation_or_asset_pair")
        );
        assert!(
            result
                .violations
                .contains(&"limit_price_deviation_exceeded")
        );
        assert!(result.violations.contains(&"fee_limit_exceeded"));
    }

    #[test]
    fn rejects_expired_and_over_notional_intents() {
        let now = 1_800_000_000_000_i64;
        let mut intent = safe_intent(now);
        intent.amount_xlm = "100".into();
        intent.expires_at_unix_ms = now - 1;
        let result = validate_intent(
            &intent,
            &intent.source_account,
            1.0,
            now,
            &RiskPolicy::default(),
        );
        assert!(result.violations.contains(&"order_notional_limit"));
        assert!(
            result
                .violations
                .contains(&"intent_expired_or_expiry_too_far")
        );
    }
}
