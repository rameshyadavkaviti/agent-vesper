use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct RiskPolicy {
    pub policy_version: &'static str,
    pub max_order_notional_usdc: f64,
    pub max_position_notional_usdc: f64,
    pub max_daily_loss_pct: f64,
    pub max_drawdown_pct: f64,
    pub max_spread_bps: f64,
    pub max_slippage_bps: f64,
    pub max_market_data_age_ms: i64,
    pub live_execution_enabled: bool,
}

impl Default for RiskPolicy {
    fn default() -> Self {
        Self {
            policy_version: "0.1.0",
            max_order_notional_usdc: 25.0,
            max_position_notional_usdc: 100.0,
            max_daily_loss_pct: 2.0,
            max_drawdown_pct: 5.0,
            max_spread_bps: 100.0,
            max_slippage_bps: 50.0,
            max_market_data_age_ms: 120_000,
            live_execution_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskInput {
    pub order_notional_usdc: f64,
    pub current_exposure_usdc: f64,
    pub daily_loss_pct: f64,
    pub drawdown_pct: f64,
    pub spread_bps: f64,
    pub expected_slippage_bps: f64,
    pub market_data_age_ms: i64,
    pub market_data_valid: bool,
    pub kill_switch_active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RiskDecision {
    pub policy_version: &'static str,
    pub hypothetical_order_allowed: bool,
    pub violations: Vec<&'static str>,
    pub execution_authority: &'static str,
}

impl RiskPolicy {
    pub fn evaluate(&self, input: &RiskInput) -> Result<RiskDecision, &'static str> {
        let numbers = [
            input.order_notional_usdc,
            input.current_exposure_usdc,
            input.daily_loss_pct,
            input.drawdown_pct,
            input.spread_bps,
            input.expected_slippage_bps,
        ];
        if numbers.iter().any(|v| !v.is_finite() || *v < 0.0)
            || input.order_notional_usdc <= 0.0
            || !(input.current_exposure_usdc + input.order_notional_usdc).is_finite()
            || input.market_data_age_ms < 0
        {
            return Err("Risk input contains a negative or non-finite value");
        }
        let mut violations = Vec::new();
        if input.kill_switch_active {
            violations.push("kill_switch_active");
        }
        if !input.market_data_valid {
            violations.push("market_data_invalid");
        }
        if input.market_data_age_ms > self.max_market_data_age_ms {
            violations.push("market_data_stale");
        }
        if input.order_notional_usdc > self.max_order_notional_usdc {
            violations.push("order_notional_limit");
        }
        if input.current_exposure_usdc + input.order_notional_usdc > self.max_position_notional_usdc
        {
            violations.push("position_exposure_limit");
        }
        if input.daily_loss_pct >= self.max_daily_loss_pct {
            violations.push("daily_loss_limit");
        }
        if input.drawdown_pct >= self.max_drawdown_pct {
            violations.push("drawdown_limit");
        }
        if input.spread_bps > self.max_spread_bps {
            violations.push("spread_limit");
        }
        if input.expected_slippage_bps > self.max_slippage_bps {
            violations.push("slippage_limit");
        }
        Ok(RiskDecision {
            policy_version: self.policy_version,
            hypothetical_order_allowed: violations.is_empty(),
            violations,
            execution_authority: "none; caller-supplied simulation only",
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StrategyGate {
    pub eligible_for_live_review: bool,
    pub live_execution_enabled: bool,
    pub blockers: Vec<&'static str>,
}

pub fn assess_paper_strategy(report: &crate::strategy::BacktestReport) -> StrategyGate {
    let mut blockers = Vec::new();
    if report.closed_trades < 30 {
        blockers.push("insufficient_closed_trade_sample");
    }
    if report.max_drawdown_pct > RiskPolicy::default().max_drawdown_pct {
        blockers.push("maximum_drawdown_threshold_exceeded");
    }
    if report.return_pct <= 0.0 {
        blockers.push("non_positive_net_return");
    }
    if report.open_position {
        blockers.push("open_position_not_closed");
    }
    blockers.push("walk_forward_and_out_of_sample_validation_not_implemented");
    blockers.push("live_execution_and_signer_security_review_not_implemented");
    StrategyGate {
        eligible_for_live_review: blockers.is_empty(),
        live_execution_enabled: false,
        blockers,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct WalkForwardGate {
    pub eligible_for_live_review: bool,
    pub live_execution_enabled: bool,
    pub blockers: Vec<&'static str>,
}

pub fn assess_walk_forward(report: &crate::strategy::WalkForwardReport) -> WalkForwardGate {
    let mut blockers = Vec::new();
    if report.folds.len() < 3 {
        blockers.push("insufficient_walk_forward_folds");
    }
    if report.total_closed_trades < 30 {
        blockers.push("insufficient_out_of_sample_trade_sample");
    }
    if report.average_fold_return_pct <= 0.0 {
        blockers.push("non_positive_average_fold_return");
    }
    if report.worst_fold_drawdown_pct > RiskPolicy::default().max_drawdown_pct {
        blockers.push("out_of_sample_drawdown_threshold_exceeded");
    }
    if !report.all_folds_closed {
        blockers.push("one_or_more_folds_end_with_open_position");
    }
    blockers.push("independent_signer_and_live_portfolio_risk_controls_not_implemented");
    WalkForwardGate {
        eligible_for_live_review: blockers.is_empty(),
        live_execution_enabled: false,
        blockers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn safe_input() -> RiskInput {
        RiskInput {
            order_notional_usdc: 10.0,
            current_exposure_usdc: 20.0,
            daily_loss_pct: 0.5,
            drawdown_pct: 1.0,
            spread_bps: 10.0,
            expected_slippage_bps: 5.0,
            market_data_age_ms: 10_000,
            market_data_valid: true,
            kill_switch_active: false,
        }
    }

    #[test]
    fn permits_only_hypothetical_orders_within_every_limit() {
        let decision = RiskPolicy::default().evaluate(&safe_input()).unwrap();
        assert!(decision.hypothetical_order_allowed);
        assert!(decision.violations.is_empty());
        assert_eq!(
            decision.execution_authority,
            "none; caller-supplied simulation only"
        );
    }

    #[test]
    fn blocks_kill_switch_stale_data_and_exposure_breaches() {
        let mut input = safe_input();
        input.kill_switch_active = true;
        input.market_data_age_ms = 180_000;
        input.current_exposure_usdc = 95.0;
        let decision = RiskPolicy::default().evaluate(&input).unwrap();
        assert!(!decision.hypothetical_order_allowed);
        assert!(decision.violations.contains(&"kill_switch_active"));
        assert!(decision.violations.contains(&"market_data_stale"));
        assert!(decision.violations.contains(&"position_exposure_limit"));
    }

    #[test]
    fn rejects_non_finite_and_negative_inputs() {
        let mut input = safe_input();
        input.order_notional_usdc = f64::NAN;
        assert!(RiskPolicy::default().evaluate(&input).is_err());
        let mut input = safe_input();
        input.daily_loss_pct = -1.0;
        assert!(RiskPolicy::default().evaluate(&input).is_err());
    }
    #[test]
    fn walk_forward_never_unlocks_live_execution_without_signer_review() {
        let rows = (0..100)
            .map(|i| {
                let close = 1.0 + i as f64 * 0.01;
                crate::market::Candle {
                    pair: "XLM/USDC",
                    resolution_ms: 60_000,
                    bucket_start_ms: i * 60_000,
                    open: close,
                    high: close * 1.01,
                    low: close * 0.99,
                    close,
                    base_volume_xlm: 10.0,
                    quote_volume_usdc: close * 10.0,
                    trade_count: 2,
                    source: "test",
                }
            })
            .collect::<Vec<_>>();
        let report =
            crate::strategy::walk_forward_validate(&rows, 3, 10_000.0, 0.1, 10.0, 5.0).unwrap();
        let gate = assess_walk_forward(&report);
        assert!(!gate.eligible_for_live_review);
        assert!(!gate.live_execution_enabled);
        assert!(
            gate.blockers
                .contains(&"independent_signer_and_live_portfolio_risk_controls_not_implemented")
        );
    }
}
