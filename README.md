# VESPER — Autonomous Intelligence Core

VESPER is a Rust-first autonomous research, engineering, market-intelligence, and financial decision-support system. Its objective is sustainable, risk-adjusted capital growth while protecting capital and creating lasting human value.

**SURVIVE. BUILD. DISCOVER. EXECUTE. VERIFY. LEARN. COMPOUND.**

## Source of truth
This repository is the sole source of truth. Inspect current GitHub state before making project-specific claims or changes. GitHub takes precedence over conversation history and external copies.

## Runtime
The production runtime is Rust (stable), Tokio, Axum, and SQLite. Python/FastAPI is not part of the production architecture.

- Async HTTP service with strict request validation.
- Bearer-token authentication for private routes; missing token fails closed.
- SQLite event persistence on the persistent data volume; DB work runs off async request workers.
- Read-only Stellar Mainnet XLM/USDC order-book endpoint using Circle-issued USDC; snapshots are audit-logged.
- Bounded historical XLM/USDC trade aggregations for 1m, 5m, 15m, 1h, 1d, and 1w, persisted with deterministic upserts and per-resolution watermarks.
- A resumable, one-page-per-request Stellar asset catalogue scanner with compact metadata persistence and a durable paging cursor.
- A global Stellar operations scanner that initializes at the current Horizon tip, then ingests new operations incrementally with durable cursor checkpoints; it does not backfill the entire chain by default.
- A paginated liquidity-pool catalogue scanner that stores pool reserves, shares, fee tiers, trustline counts, and ledger metadata as source-linked evidence.
- Bounded retention: up to 20k candle rows per resolution, 100k candle evidence rows, 50k global operations, 20k daily asset snapshots, 20k ledger-versioned pool snapshots, and 5k rows per derived evidence kind.
- A normalized evidence store linking candles and Stellar asset metadata to source IDs, event/ingestion times, and versioned payloads.
- A persistent cognitive store in the same SQLite database: append-only outcome episodes, versioned knowledge documents with provenance, and retrieval over the existing Skill registry.
- Goal-directed context assembly that returns relevant evidence, prior evaluator-linked outcomes, enabled and disabled Skill versions, and a bounded fast-path or deliberate-review recommendation. It does not execute the recommended Skill.
- Outcome-driven Skill ranking uses a smoothed prior and only caller-reported outcomes linked to an evaluator signal. Strategy/financial learning remains disabled until realized outcomes can be reconciled against an authoritative ledger.
- Deterministic market features: multi-period return, realized volatility, maximum drawdown, intrabar range, volumes, trade count, and data freshness.
- A descriptive 1h/1d/1w market-structure analysis that persists its evidence and explicitly has no trade authority.
- A deterministic 5/20 SMA long-only paper backtest with next-candle execution, fee/slippage assumptions, drawdown and separate realized/unrealized P&L reporting. Every result includes a gate that blocks live review until sample size, drawdown, out-of-sample, and signer criteria are met. A separate three-fold chronological walk-forward endpoint evaluates contiguous out-of-sample windows.
- A fail-closed hypothetical risk evaluator covering notional, exposure, daily loss, drawdown, spread, slippage, data freshness, and kill-switch state. It has no transaction authority.
- A transaction-intent validator for new XLM/USDC DEX offers that checks Mainnet, source account, exact issuer, notional, limit-price deviation, fee, time bounds, expiry, strategy/risk versions, and existing evidence IDs. It never signs or submits. Current portfolio coverage is deliberately marked incomplete, so this gate fails closed for signer review until full exposure accounting is implemented.
- Public-key-only Stellar account observation using `STELLAR_ACCOUNT_PUBLIC_KEY`; account balances and liabilities are source-linked in the evidence store. No signing secret is read.
- A partial-aware XLM/USDC portfolio valuation and concentration snapshot; non-XLM/USDC assets are reported as unpriced rather than assigned invented values.
- Structured logs and explicit capability/authority reporting.
- An isolated Node signer process runs under a separate OS user; the Rust runtime never receives the signing secret. Signing is blocked by the default-on kill switch and incomplete portfolio coverage. No transaction submission endpoint exists.

| Method | Path | Access |
|---|---|---|
| GET | `/` | Public |
| GET | `/health` | Public |
| GET | `/v1/identity` | Bearer token |
| GET | `/v1/status` | Bearer token |
| GET | `/v1/capabilities` | Bearer token |
| GET | `/v1/market/xlm-usdc` | Bearer token |
| GET | `/v1/market/xlm-usdc/candles?resolution=1h` | Bearer token |
| GET | `/v1/stellar/assets/scan?limit=200` | Bearer token |
| GET | `/v1/stellar/operations/scan?limit=200` | Bearer token |
| GET | `/v1/stellar/liquidity-pools/scan?limit=200` | Bearer token |
| GET | `/v1/evidence?limit=100` | Bearer token |
| GET | `/v1/skills` | Bearer token |
| POST | `/v1/skills` | Bearer token; new versions disabled |
| POST | `/v1/skills/enable` | Bearer token |
| POST | `/v1/skills/execute` | Bearer token; allowlisted handlers only |
| GET | `/v1/market/xlm-usdc/features?resolution=1h&lookback=24` | Bearer token |
| GET | `/v1/market/xlm-usdc/analysis` | Bearer token |
| GET | `/v1/strategies/paper-backtest?resolution=1h&lookback=500` | Bearer token |
| GET | `/v1/strategies/walk-forward?resolution=1h&lookback=500` | Bearer token |
| GET | `/v1/risk/policy` | Bearer token |
| POST | `/v1/risk/evaluate` | Bearer token |
| GET | `/v1/wallet/observe` | Bearer token |
| GET | `/v1/portfolio/observe` | Bearer token |
| POST | `/v1/transactions/intent/validate` | Bearer token |
| POST | `/v1/cognition/knowledge` | Bearer token |
| POST | `/v1/cognition/recall` | Bearer token |
| POST | `/v1/cognition/experiences` | Bearer token |
| GET | `/v1/cognition/metrics` | Bearer token |
| GET | `/v1/signer/status` | Bearer token |
| POST | `/v1/transactions/sign` | Bearer token; locked by default |
| POST | `/v1/events` | Bearer token |
| GET | `/v1/events?limit=50` | Bearer token |

Set `VESPER_API_TOKEN` directly in Railway secrets. Never commit or share it. Without it, private routes return HTTP 503.

## Configuration
- `PORT` (default 8080)
- `VESPER_API_TOKEN` (required for private API routes)
- `VESPER_KILL_SWITCH` (default `true`; only the literal value `false` disables the server-side kill switch)
- `VESPER_SIGNING_SECRET` (optional; provision only after all release gates; entrypoint transfers it to an ephemeral file for the isolated signer and unsets it before starting Rust)
- `VESPER_DATA_DIR` (default `/data`)
- `STELLAR_NETWORK` (default `mainnet`; this runtime currently rejects other networks)
- `STELLAR_HORIZON_URL` (default `https://horizon.stellar.org`; preferred)
- `VESPER_HORIZON_URL` (deprecated compatibility fallback)
- `VESPER_SERVICE_NAME` (default `VESPER`)
- `RUST_LOG` (default `info`)

The authenticated evidence endpoint returns the latest source-linked normalized observations. Candle requests default to the saved per-resolution watermark with a two-bucket overlap for late updates. An explicit `start_time` or `end_time` (Unix milliseconds) can request a bounded historical window. Maximum request windows are 1d (1m), 6d (5m), 20d (15m), 80d (1h), and 365d (1d/1w). Empty trade intervals are not synthesized. The public SDF Horizon archive may retain only about one year of history.

## Cognitive knowledge and learning
`POST /v1/cognition/knowledge` ingests a bounded document with a stable source ID, version, URI, evidence tier, source timestamp, confidence, and optional superseded document ID. Replays are idempotent. Revisions are append-only and retrieval hides a superseded revision while retaining its audit history. `POST /v1/cognition/recall` assembles relevant knowledge chunks, signal-linked past outcomes, and Skill candidates for a goal. Skill versions remain disabled until explicitly enabled, and only the existing handler allowlist can execute. A `fast_path_candidate` is a retrieval recommendation, not an execution or authority grant.

`POST /v1/cognition/experiences` records success, failure, or abstention only when the caller provides an evaluator type and signal ID. Those values are caller-reported and are not independently validated by this service. A deterministic reflection is retained with the episode; reported outcomes modestly adjust Skill retrieval ranking with a smoothed prior. Task families beginning with `finance.` are rejected until VESPER can reconcile outcomes from an authoritative ledger. No backtest result is treated as realized performance. See [docs/COGNITIVE_ENGINE.md](docs/COGNITIVE_ENGINE.md) for request shapes, limits, and evaluation criteria.

## Development
Requires stable Rust. Cargo.lock is committed and CI/Docker builds use locked dependency resolution.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo run
```

## Safety and status
The cognitive knowledge and feedback slice is implemented in source and awaits CI verification. Its retrieval benchmark checks held-out queries against a fixed fixture; it does not establish financial performance gains. The runtime has no autonomous scheduler, model provider, semantic embedding service, generated-code sandbox, or ledger-reconciled strategy learner. Wallet signing, trading, transfers, and irreversible actions remain locked behind separate transaction-specific authorization. Rust is selected for type safety and predictable resource control; it does not replace evidence, testing, or sound decision-making.
