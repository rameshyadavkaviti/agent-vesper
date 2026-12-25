# VESPER Implementation Roadmap

## Mission and completion definition

Build a low-cost, Rust-first intelligence and decision-support runtime for Stellar Mainnet XLM/USDC. The system must observe first, explain evidence, quantify uncertainty, protect capital, and only later be allowed to construct and sign transactions. "Autonomous" does not mean unrestricted authority.

The first release is complete only when read-only intelligence, durable evidence, strategy evaluation, risk limits, operational recovery, and a tested paper-trading loop work together. Live signing remains a separate final gate.

## Engineering principles

1. GitHub is the sole source of truth.
2. Keep the existing Rust + Tokio + Axum + SQLite architecture unless measurements justify a change.
3. Prefer public Stellar Horizon data and local persistence; add paid providers only when free sources demonstrably fail a required quality or availability target.
4. Ingest incrementally, persist checkpoints, deduplicate deterministically, and bound every page, query window, payload, and retention policy.
5. Separate observations, derived features, hypotheses, decisions, and actions in storage.
6. Every decision must be reproducible from timestamped evidence and versioned strategy/configuration.
7. No private key in source control, chat, logs, analytics, crash reports, or general application memory.
8. No live transaction path until paper trading and risk gates are independently tested.
9. Never auto-deploy during development. Deployment integration remains disconnected by operator choice.

## Ordered implementation stages

### Stage 0 — Baseline and source integrity
- Inspect repository, branch, runtime, configuration, CI, and current deployment state.
- Establish exact implementation claims and known gaps.
- Acceptance: source and deployment states are not conflated; current CI result is recorded.

### Stage 1 — Runtime hardening
- Enforce Mainnet configuration explicitly.
- Prefer the existing STELLAR_HORIZON_URL variable, retaining a documented compatibility fallback if needed.
- Reject invalid, locked, or crossed order books; reject non-finite, non-positive values.
- Keep HTTP timeouts bounded and errors fail-closed.
- Add integration coverage for auth, health, event persistence, and invalid input.
- Add Cargo.lock and use locked dependency resolution once generated and checked in.
- Acceptance: CI passes; no network or transaction side effects are introduced.

### Stage 2 — Historical market data
- Use Horizon trade_aggregations for XLM/USDC.
- Support Horizon resolutions: 1m, 5m, 15m, 1h, 1d, and 1w.
- Expose bounded time-range queries; enforce maximum windows and response/page limits.
- Store normalized OHLCV-like aggregates, trade count, source, resolution, and retrieval metadata.
- Persist per-resolution watermarks; overlap a small correction window and upsert on (pair, resolution, bucket_start).
- Never infer zero-volume candles for missing periods unless the data model explicitly marks them as synthetic.
- Acceptance: repeat scans do not duplicate records; interrupted scans resume from persisted watermarks; timestamps and volume units are tested.

### Stage 3 — Stellar public-network evidence
- [x] Add a one-page-per-request asset catalogue scanner with durable cursor and compact metadata upserts.
- [x] Add a global operations scanner that starts at the current Horizon tip and persists new operation evidence with a durable cursor; historical backfill remains a separate bounded task.
- [x] Add a paginated liquidity-pool catalogue scanner with source-linked reserve/share/fee/trustline metadata.
- Incrementally ingest trades, liquidity pools, asset metadata, account/operation events, and relevant ledger activity.
- Use durable cursors/checkpoints, deduplication keys, bounded batches, and backpressure.
- Keep raw payload retention selective; persist compact normalized facts plus source identifiers.
- Identify large-holder and liquidity changes using reproducible thresholds, not unsupported labels.
- Acceptance: restart-safe ingestion, bounded storage growth, and source traceability.

### Stage 4 — Evidence and feature store
- [x] Add versioned source-linked evidence records for candle and asset observations, with event/ingestion timestamps and provenance.
- [x] Expose a bounded authenticated evidence query endpoint.
- [x] Derive and persist deterministic returns, realized volatility, drawdown, range, volume, trade-count, and freshness features.
- Separate raw observations from normalized facts, derived features, hypotheses, and decisions.
- Track event time, ingestion time, source, confidence, freshness, and schema version.
- Compute multi-horizon returns, realized volatility, volume/flow anomalies, spread/depth, liquidity concentration, and regime indicators.
- Detect stale, conflicting, incomplete, and anomalous data.
- Acceptance: each feature can be regenerated and traced to source records.

### Stage 5 — Research and analysis core
- [x] Add deterministic 1h/1d/1w market-structure alignment and data-quality analysis from persisted candles.
- [x] Persist analysis snapshots with evidence provenance and observe-only authority.
- Combine market structure, on-chain activity, macro/news context, and public sentiment only when sources are available and timestamped.
- Distinguish facts, estimates, hypotheses, and forecasts.
- Require evidence citations/IDs for every material claim.
- Produce scenario probabilities with calibration history, not unsupported certainty.
- Acceptance: analysis output includes evidence, uncertainty, invalidation conditions, and freshness.

### Stage 6 — Strategy lab and paper trading
- [x] Add a versioned 5/20 SMA long-only paper backtest with next-candle execution, explicit fee/slippage assumptions, and realized/unrealized P&L separation.
- [x] Add a strategy gate that blocks live review without sufficient sample size, drawdown compliance, out-of-sample validation, and signer review.
- [x] Add three-fold chronological walk-forward evaluation with per-fold metrics and an explicit live-review blocker.
- Define strategies as versioned, deterministic rules or models.
- Backtest with realistic fees, spreads, slippage, liquidity constraints, and no look-ahead bias.
- Use walk-forward and out-of-sample evaluation; record parameter provenance.
- Paper-trade live market data with realistic order-book fills and latency assumptions.
- Measure realized simulated P/L, drawdown, turnover, exposure, win/loss distribution, and risk-adjusted returns.
- Acceptance: no strategy is eligible for live execution without passing minimum sample, drawdown, and robustness gates fixed before evaluation.

### Stage 7 — Risk and portfolio control
- [x] Add provisional fail-closed hypothetical checks for order notional, aggregate exposure, daily loss, drawdown, spread, slippage, data freshness, and kill switch.
- [x] Add a partial-aware XLM/USDC wallet valuation and concentration observer; unpriced assets are never assigned guessed values.
- Define max position, max notional, per-trade risk, daily loss, drawdown, concentration, liquidity, and exposure limits.
- Include fee, slippage, spread, network fee, sequence number, trustline, reserve, and issuer risks.
- Add a global kill switch and fail-safe behavior on stale data, API errors, clock anomalies, or uncertain transaction outcomes.
- Require pre-trade simulation and a second independent policy validation.
- Acceptance: adversarial tests prove every limit blocks prohibited transactions.

### Stage 8 — Wallet observation and isolated signing
- [x] Add public-key-only Stellar account observation and source-linked balance/liability snapshots.
- Start with public-key-only account observation; never require a secret for read-only access.
- Keep signing isolated from the analysis runtime, ideally in a separate minimal signer process/service.
- Accept only a fully specified, policy-approved transaction envelope; independently decode and validate destination, asset, amount, fee, sequence, memo, expiry, and network.
- Sign only after policy approval and operator-defined authorization. Never expose secret material to the research or model layer.
- Add idempotency, transaction hash tracking, submission state reconciliation, and safe stop on ambiguous outcomes.
- Acceptance: testnet end-to-end tests, negative tests, key isolation review, and recovery drills pass before any mainnet signing.

### Stage 9 — Controlled activation
- Deploy deliberately only after all previous acceptance criteria pass.
- Operator manually provisions the signing secret in the isolated secret manager; the value is never sent to ChatGPT or committed.
- Keep live execution disabled by default; activation also requires explicit risk configuration and an operator-controlled enable flag.
- Begin with tiny capped exposure and a monitored canary, then expand only from measured evidence.
- Acceptance: health, monitoring, kill switch, auditability, rollback, and incident recovery are verified.

## Operational constraints

- Keep one runtime service and the existing SQLite volume until measured load requires scaling.
- Avoid always-on scanners and high-frequency polling before a measured benefit exists.
- Prefer on-demand or low-frequency incremental ingestion with bounded request budgets.
- Never create a Railway deployment as a side effect of source commits. The source integration remains disconnected until the operator explicitly reconnects it for the final deployment.
- Keep secrets out of GitHub, CI logs, and issue/PR text.
