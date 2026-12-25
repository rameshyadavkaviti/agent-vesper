use crate::market::Candle;
use serde::Serialize;

const FAST_WINDOW: usize = 5;
const SLOW_WINDOW: usize = 20;

#[derive(Debug, Clone, Serialize)]
pub struct PaperTrade {
    pub entry_time_ms: i64,
    pub exit_time_ms: Option<i64>,
    pub entry_price: f64,
    pub exit_price: Option<f64>,
    pub quantity_xlm: f64,
    pub entry_fee_usdc: f64,
    pub exit_fee_usdc: Option<f64>,
    pub realized_pnl_usdc: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BacktestReport {
    pub schema_version: &'static str,
    pub strategy_id: &'static str,
    pub strategy_version: &'static str,
    pub pair: &'static str,
    pub resolution_ms: i64,
    pub observations: usize,
    pub evaluation_start_ms: i64,
    pub evaluation_end_ms: i64,
    pub initial_equity_usdc: f64,
    pub final_equity_usdc: f64,
    pub realized_pnl_usdc: f64,
    pub unrealized_pnl_usdc: f64,
    pub total_fees_usdc: f64,
    pub return_pct: f64,
    pub max_drawdown_pct: f64,
    pub closed_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub open_position: bool,
    pub assumptions: Vec<&'static str>,
    pub trades: Vec<PaperTrade>,
}

struct Position {
    entry_time_ms: i64,
    entry_price: f64,
    quantity: f64,
    entry_fee: f64,
}

pub fn sma_cross_backtest(
    candles: &[Candle],
    initial_equity: f64,
    allocation_fraction: f64,
    fee_bps: f64,
    slippage_bps: f64,
) -> Result<BacktestReport, String> {
    sma_cross_backtest_from(
        candles,
        SLOW_WINDOW - 1,
        initial_equity,
        allocation_fraction,
        fee_bps,
        slippage_bps,
    )
}

pub fn sma_cross_backtest_from(
    candles: &[Candle],
    evaluation_start_index: usize,
    initial_equity: f64,
    allocation_fraction: f64,
    fee_bps: f64,
    slippage_bps: f64,
) -> Result<BacktestReport, String> {
    if candles.len() < SLOW_WINDOW + 1
        || evaluation_start_index < SLOW_WINDOW - 1
        || evaluation_start_index >= candles.len() - 1
    {
        return Err("At least 21 candles are required for the 5/20 SMA strategy".into());
    }
    if !initial_equity.is_finite()
        || initial_equity <= 0.0
        || !allocation_fraction.is_finite()
        || !(0.0..=1.0).contains(&allocation_fraction)
        || allocation_fraction == 0.0
        || !fee_bps.is_finite()
        || !(0.0..=1_000.0).contains(&fee_bps)
        || !slippage_bps.is_finite()
        || !(0.0..=1_000.0).contains(&slippage_bps)
    {
        return Err("Invalid paper backtest configuration".into());
    }
    let resolution_ms = candles[0].resolution_ms;
    if candles.iter().any(|c| {
        c.pair != "XLM/USDC"
            || c.resolution_ms != resolution_ms
            || !c.open.is_finite()
            || c.open <= 0.0
            || !c.close.is_finite()
            || c.close <= 0.0
    }) {
        return Err("Invalid or mixed candle series".into());
    }
    if candles
        .windows(2)
        .any(|w| w[0].bucket_start_ms >= w[1].bucket_start_ms)
    {
        return Err("Candle series must be strictly time-ordered".into());
    }

    let fee_rate = fee_bps / 10_000.0;
    let slippage_rate = slippage_bps / 10_000.0;
    let notional = initial_equity * allocation_fraction;
    let mut position: Option<Position> = None;
    let mut trades = Vec::new();
    let mut realized_pnl = 0.0;
    let mut total_fees = 0.0;
    let mut winning = 0;
    let mut losing = 0;
    let mut equity_peak = initial_equity;
    let mut max_drawdown = 0.0_f64;

    for index in evaluation_start_index..(candles.len() - 1) {
        let fast_start = index + 1 - FAST_WINDOW;
        let fast_sma = candles[fast_start..=index]
            .iter()
            .map(|c| c.close)
            .sum::<f64>()
            / FAST_WINDOW as f64;
        let slow_start = index + 1 - SLOW_WINDOW;
        let slow_sma = candles[slow_start..=index]
            .iter()
            .map(|c| c.close)
            .sum::<f64>()
            / SLOW_WINDOW as f64;
        let execution = &candles[index + 1];

        if position.is_none() && fast_sma > slow_sma {
            let fill = execution.open * (1.0 + slippage_rate);
            let quantity = notional / fill;
            let fee = notional * fee_rate;
            position = Some(Position {
                entry_time_ms: execution.bucket_start_ms,
                entry_price: fill,
                quantity,
                entry_fee: fee,
            });
            total_fees += fee;
        } else if position.is_some() && fast_sma <= slow_sma {
            let pos = position
                .take()
                .ok_or("Position state changed unexpectedly")?;
            let fill = execution.open * (1.0 - slippage_rate);
            let proceeds = pos.quantity * fill;
            let exit_fee = proceeds * fee_rate;
            let cost = pos.quantity * pos.entry_price + pos.entry_fee;
            let pnl = proceeds - exit_fee - cost;
            realized_pnl += pnl;
            total_fees += exit_fee;
            if pnl > 0.0 {
                winning += 1;
            } else {
                losing += 1;
            }
            trades.push(PaperTrade {
                entry_time_ms: pos.entry_time_ms,
                exit_time_ms: Some(execution.bucket_start_ms),
                entry_price: pos.entry_price,
                exit_price: Some(fill),
                quantity_xlm: pos.quantity,
                entry_fee_usdc: pos.entry_fee,
                exit_fee_usdc: Some(exit_fee),
                realized_pnl_usdc: Some(pnl),
            });
        }

        let mark = execution.close;
        let unrealized = position
            .as_ref()
            .map(|pos| {
                let exit_value = pos.quantity * mark * (1.0 - slippage_rate);
                exit_value * (1.0 - fee_rate) - (pos.quantity * pos.entry_price + pos.entry_fee)
            })
            .unwrap_or(0.0);
        let equity = initial_equity + realized_pnl + unrealized;
        equity_peak = equity_peak.max(equity);
        if equity_peak > 0.0 {
            max_drawdown = max_drawdown.max((equity_peak - equity) / equity_peak);
        }
    }

    let unrealized_pnl = position
        .as_ref()
        .map(|pos| {
            let mark = candles.last().map(|c| c.close).unwrap_or(pos.entry_price);
            let exit_value = pos.quantity * mark * (1.0 - slippage_rate);
            exit_value * (1.0 - fee_rate) - (pos.quantity * pos.entry_price + pos.entry_fee)
        })
        .unwrap_or(0.0);
    if let Some(pos) = position {
        trades.push(PaperTrade {
            entry_time_ms: pos.entry_time_ms,
            exit_time_ms: None,
            entry_price: pos.entry_price,
            exit_price: None,
            quantity_xlm: pos.quantity,
            entry_fee_usdc: pos.entry_fee,
            exit_fee_usdc: None,
            realized_pnl_usdc: None,
        });
    }
    let final_equity = initial_equity + realized_pnl + unrealized_pnl;
    Ok(BacktestReport {
        schema_version: "1.0",
        strategy_id: "sma_crossover_long_only",
        strategy_version: "0.1.0",
        pair: "XLM/USDC",
        resolution_ms,
        observations: candles.len() - evaluation_start_index,
        evaluation_start_ms: candles[evaluation_start_index].bucket_start_ms,
        evaluation_end_ms: candles
            .last()
            .map(|c| c.bucket_start_ms)
            .unwrap_or(candles[evaluation_start_index].bucket_start_ms),
        initial_equity_usdc: initial_equity,
        final_equity_usdc: final_equity,
        realized_pnl_usdc: realized_pnl,
        unrealized_pnl_usdc: unrealized_pnl,
        total_fees_usdc: total_fees,
        return_pct: (final_equity / initial_equity - 1.0) * 100.0,
        max_drawdown_pct: max_drawdown * 100.0,
        closed_trades: winning + losing,
        winning_trades: winning,
        losing_trades: losing,
        open_position: trades.last().is_some_and(|t| t.exit_time_ms.is_none()),
        assumptions: vec![
            "This is a deterministic paper backtest only; it cannot submit transactions.",
            "Signals use completed candle closes and execute at the next candle open to avoid look-ahead.",
            "Position notional is a fixed fraction of initial virtual equity; no leverage or compounding is used.",
            "Fees and slippage are user-configurable assumptions, not measured historical execution costs.",
            "OHLCV candles cannot model order-book queue position, partial fills, or intrabar execution paths.",
            "Open-position P/L is marked-to-market and is not realized P/L.",
        ],
        trades,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct WalkForwardReport {
    pub schema_version: &'static str,
    pub strategy_id: &'static str,
    pub strategy_version: &'static str,
    pub folds: Vec<BacktestReport>,
    pub total_closed_trades: usize,
    pub average_fold_return_pct: f64,
    pub worst_fold_drawdown_pct: f64,
    pub aggregate_realized_pnl_usdc: f64,
    pub aggregate_fees_usdc: f64,
    pub all_folds_closed: bool,
}

pub fn walk_forward_validate(
    candles: &[Candle],
    fold_count: usize,
    initial_equity: f64,
    allocation_fraction: f64,
    fee_bps: f64,
    slippage_bps: f64,
) -> Result<WalkForwardReport, String> {
    if fold_count < 2 || candles.len() < SLOW_WINDOW + fold_count * 2 {
        return Err("Insufficient candles for requested walk-forward folds".into());
    }
    let warmup = SLOW_WINDOW - 1;
    let fold_size = (candles.len() - warmup) / fold_count;
    if fold_size < 2 {
        return Err("Each walk-forward fold requires at least two evaluation candles".into());
    }
    let mut folds = Vec::with_capacity(fold_count);
    for fold in 0..fold_count {
        let eval_start = warmup + fold * fold_size;
        let eval_end = if fold + 1 == fold_count {
            candles.len()
        } else {
            warmup + (fold + 1) * fold_size
        };
        let slice_start = eval_start - warmup;
        let window = &candles[slice_start..eval_end];
        folds.push(sma_cross_backtest_from(
            window,
            warmup,
            initial_equity,
            allocation_fraction,
            fee_bps,
            slippage_bps,
        )?);
    }
    let total_closed_trades = folds.iter().map(|f| f.closed_trades).sum();
    let average_fold_return_pct =
        folds.iter().map(|f| f.return_pct).sum::<f64>() / folds.len() as f64;
    let worst_fold_drawdown_pct = folds
        .iter()
        .map(|f| f.max_drawdown_pct)
        .fold(0.0_f64, f64::max);
    let aggregate_realized_pnl_usdc = folds.iter().map(|f| f.realized_pnl_usdc).sum();
    let aggregate_fees_usdc = folds.iter().map(|f| f.total_fees_usdc).sum();
    let all_folds_closed = folds.iter().all(|f| !f.open_position);
    Ok(WalkForwardReport {
        schema_version: "1.0",
        strategy_id: "sma_crossover_long_only",
        strategy_version: "0.1.0",
        folds,
        total_closed_trades,
        average_fold_return_pct,
        worst_fold_drawdown_pct,
        aggregate_realized_pnl_usdc,
        aggregate_fees_usdc,
        all_folds_closed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candle(time: i64, close: f64) -> Candle {
        Candle {
            pair: "XLM/USDC",
            resolution_ms: 60_000,
            bucket_start_ms: time,
            open: close,
            high: close * 1.01,
            low: close * 0.99,
            close,
            base_volume_xlm: 10.0,
            quote_volume_usdc: close * 10.0,
            trade_count: 2,
            source: "test",
        }
    }

    #[test]
    fn walk_forward_uses_separate_chronological_folds_and_keeps_live_blocked() {
        let rows = (0..100)
            .map(|i| candle(i * 60_000, 1.0 + i as f64 * 0.01))
            .collect::<Vec<_>>();
        let report = walk_forward_validate(&rows, 3, 10_000.0, 0.1, 10.0, 5.0).unwrap();
        assert_eq!(report.folds.len(), 3);
        assert!(report.folds[0].evaluation_end_ms < report.folds[1].evaluation_start_ms);
        assert_eq!(report.total_closed_trades, 0);
        assert!(!report.all_folds_closed);
    }

    #[test]
    fn rejects_insufficient_history() {
        let rows = (0..20).map(|i| candle(i * 60_000, 1.0)).collect::<Vec<_>>();
        assert!(sma_cross_backtest(&rows, 10_000.0, 0.1, 10.0, 5.0).is_err());
    }

    #[test]
    fn rising_series_enters_paper_position_without_realized_profit_claim() {
        let rows = (0..30)
            .map(|i| candle(i * 60_000, 1.0 + i as f64 * 0.01))
            .collect::<Vec<_>>();
        let report = sma_cross_backtest(&rows, 10_000.0, 0.1, 10.0, 5.0).unwrap();
        assert!(report.open_position);
        assert_eq!(report.closed_trades, 0);
        assert_eq!(report.realized_pnl_usdc, 0.0);
        assert!(report.unrealized_pnl_usdc > 0.0);
    }
}
