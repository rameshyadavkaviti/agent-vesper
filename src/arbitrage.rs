use serde::{Deserialize, Serialize};

pub const PAPER_CAPITAL_USDC: f64 = 1_000.0;
pub const MAX_CYCLE_ALLOCATION_PCT: f64 = 10.0;
pub const MAX_QUOTE_AGE_MS: i64 = 5_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CycleQuote {
    pub cycle_id: String,
    pub asset_a: String,
    pub asset_b: String,
    pub asset_c: String,
    pub input_usdc: f64,
    pub leg1_output: f64,
    pub leg2_input: f64,
    pub leg2_output: f64,
    pub leg3_input: f64,
    pub leg3_output_usdc: f64,
    pub leg1_fee_bps: f64,
    pub leg2_fee_bps: f64,
    pub leg3_fee_bps: f64,
    pub slippage_buffer_bps: f64,
    pub estimated_network_fee_usdc: f64,
    pub quoted_at_ms: i64,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CycleEvaluation {
    pub schema_version: &'static str,
    pub strategy_id: &'static str,
    pub mode: &'static str,
    pub cycle_id: String,
    pub paper_capital_usdc: f64,
    pub input_usdc: f64,
    pub gross_output_usdc: f64,
    pub gross_profit_usdc: f64,
    pub estimated_fees_usdc: f64,
    pub slippage_reserve_usdc: f64,
    pub estimated_network_fee_usdc: f64,
    pub net_profit_usdc: f64,
    pub net_return_pct: f64,
    pub quote_age_ms: i64,
    pub status: &'static str,
    pub reasons: Vec<&'static str>,
    pub authority: &'static str,
}

pub fn evaluate_cycle(quote: &CycleQuote, now_ms: i64) -> Result<CycleEvaluation, &'static str> {
    if quote.cycle_id.trim().is_empty()
        || quote.cycle_id.len() > 100
        || quote.source.trim().is_empty()
        || quote.source.len() > 200
        || [&quote.asset_a, &quote.asset_b, &quote.asset_c]
            .iter()
            .any(|a| a.trim().is_empty() || a.len() > 100)
        || quote.asset_a == quote.asset_b
        || quote.asset_b == quote.asset_c
        || quote.asset_c == quote.asset_a
    {
        return Err("invalid_cycle_identity");
    }

    let values = [
        quote.input_usdc,
        quote.leg1_output,
        quote.leg2_input,
        quote.leg2_output,
        quote.leg3_input,
        quote.leg3_output_usdc,
        quote.leg1_fee_bps,
        quote.leg2_fee_bps,
        quote.leg3_fee_bps,
        quote.slippage_buffer_bps,
        quote.estimated_network_fee_usdc,
    ];
    if values.iter().any(|v| !v.is_finite() || *v < 0.0)
        || quote.input_usdc <= 0.0
        || quote.leg1_output <= 0.0
        || quote.leg2_input <= 0.0
        || quote.leg2_output <= 0.0
        || quote.leg3_input <= 0.0
        || quote.leg3_output_usdc <= 0.0
        || [
            quote.leg1_fee_bps,
            quote.leg2_fee_bps,
            quote.leg3_fee_bps,
            quote.slippage_buffer_bps,
        ]
        .iter()
        .any(|v| *v > 1_000.0)
        || quote.estimated_network_fee_usdc > quote.input_usdc
    {
        return Err("invalid_quote_values");
    }

    let quote_age_ms = now_ms
        .checked_sub(quote.quoted_at_ms)
        .ok_or("invalid_quote_time")?;
    if quote_age_ms < 0 {
        return Err("quote_from_future");
    }
    let chain_tolerance = 1e-8_f64;
    if (quote.leg2_input - quote.leg1_output).abs() > chain_tolerance * quote.leg1_output.max(1.0)
        || (quote.leg3_input - quote.leg2_output).abs()
            > chain_tolerance * quote.leg2_output.max(1.0)
    {
        return Err("cycle_leg_amount_mismatch");
    }

    let max_input = PAPER_CAPITAL_USDC * MAX_CYCLE_ALLOCATION_PCT / 100.0;
    if quote.input_usdc > max_input {
        return Err("cycle_exceeds_paper_allocation_limit");
    }

    let gross_output = quote.leg3_output_usdc;
    let gross_profit = gross_output - quote.input_usdc;
    let fee_rates = [
        quote.leg1_fee_bps / 10_000.0,
        quote.leg2_fee_bps / 10_000.0,
        quote.leg3_fee_bps / 10_000.0,
    ];
    let estimated_fees = quote.input_usdc * fee_rates.iter().sum::<f64>();
    let slippage_reserve = quote.input_usdc * quote.slippage_buffer_bps * 3.0 / 10_000.0;
    let net_profit =
        gross_profit - estimated_fees - slippage_reserve - quote.estimated_network_fee_usdc;
    let net_return_pct = net_profit / quote.input_usdc * 100.0;

    if !gross_profit.is_finite()
        || !estimated_fees.is_finite()
        || !slippage_reserve.is_finite()
        || !net_profit.is_finite()
        || !net_return_pct.is_finite()
    {
        return Err("non_finite_evaluation");
    }

    let mut reasons = Vec::new();
    if quote_age_ms > MAX_QUOTE_AGE_MS {
        reasons.push("quote_stale");
    }
    if gross_profit <= 0.0 {
        reasons.push("no_gross_arbitrage_edge");
    }
    if net_profit <= 0.0 {
        reasons.push("net_profit_not_positive_after_costs");
    }

    let status = if reasons.is_empty() {
        "paper_candidate"
    } else {
        "rejected"
    };
    Ok(CycleEvaluation {
        schema_version: "1.0",
        strategy_id: "stellar.triangular_arbitrage",
        mode: "paper_only",
        cycle_id: quote.cycle_id.clone(),
        paper_capital_usdc: PAPER_CAPITAL_USDC,
        input_usdc: quote.input_usdc,
        gross_output_usdc: gross_output,
        gross_profit_usdc: gross_profit,
        estimated_fees_usdc: estimated_fees,
        slippage_reserve_usdc: slippage_reserve,
        estimated_network_fee_usdc: quote.estimated_network_fee_usdc,
        net_profit_usdc: net_profit,
        net_return_pct,
        quote_age_ms,
        status,
        reasons,
        authority: "simulation_only_no_signing_no_submission",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote() -> CycleQuote {
        CycleQuote {
            cycle_id: "xlm-usdc-asset-xlm-1".into(),
            asset_a: "USDC".into(),
            asset_b: "XLM".into(),
            asset_c: "ASSET_X".into(),
            input_usdc: 100.0,
            leg1_output: 100.0,
            leg2_input: 100.0,
            leg2_output: 101.0,
            leg3_input: 101.0,
            leg3_output_usdc: 102.0,
            leg1_fee_bps: 10.0,
            leg2_fee_bps: 10.0,
            leg3_fee_bps: 10.0,
            slippage_buffer_bps: 5.0,
            estimated_network_fee_usdc: 0.01,
            quoted_at_ms: 10_000,
            source: "fixture".into(),
        }
    }

    #[test]
    fn accepts_positive_net_cycle_with_fresh_quotes() {
        let result = evaluate_cycle(&quote(), 11_000).unwrap();
        assert_eq!(result.status, "paper_candidate");
        assert!(result.net_profit_usdc > 0.0);
        assert_eq!(result.paper_capital_usdc, 1_000.0);
    }

    #[test]
    fn rejects_cycle_when_costs_erase_edge() {
        let mut q = quote();
        q.leg3_output_usdc = 100.1;
        let result = evaluate_cycle(&q, 11_000).unwrap();
        assert_eq!(result.status, "rejected");
        assert!(
            result
                .reasons
                .contains(&"net_profit_not_positive_after_costs")
        );
    }

    #[test]
    fn rejects_stale_quote() {
        let result = evaluate_cycle(&quote(), 20_001).unwrap();
        assert_eq!(result.status, "rejected");
        assert!(result.reasons.contains(&"quote_stale"));
    }

    #[test]
    fn enforces_ten_percent_paper_allocation() {
        let mut q = quote();
        q.input_usdc = 100.01;
        assert!(matches!(
            evaluate_cycle(&q, 11_000),
            Err("cycle_exceeds_paper_allocation_limit")
        ));
    }

    #[test]
    fn rejects_future_quotes_and_invalid_assets() {
        assert!(matches!(
            evaluate_cycle(&quote(), 9_999),
            Err("quote_from_future")
        ));
        let mut q = quote();
        q.asset_c = q.asset_a.clone();
        assert!(matches!(
            evaluate_cycle(&q, 11_000),
            Err("invalid_cycle_identity")
        ));
    }
}
