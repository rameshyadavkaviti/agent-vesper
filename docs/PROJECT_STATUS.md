# VESPER Project Status

**Last assessed:** 2026-12-31 (UTC)  
**Repository:** rameshyadavkaviti/agent-vesper  
**Default branch:** main  
**Latest verified commit:** 7cc59e0cad8ec27073a49e037f4a87764362538d  
**Status:** Rust runtime and first read-only Stellar order-book slice are implemented in source. CI run 13 passed. The newest market-data commit has not been deployed or verified in production.

## Verified repository state

- Stable Rust is the production implementation language (ADR-007).
- The production HTTP runtime uses Tokio and Axum.
- Private API routes use fail-closed bearer-token authentication.
- SQLite operational event persistence is retained; database work runs in blocking tasks outside async request workers.
- Python, FastAPI, Uvicorn, and their runtime/test dependencies have been removed from the repository.
- GitHub Actions run 13 for commit `7cc59e0cad8ec27073a49e037f4a87764362538d` completed successfully: Rust formatting, Clippy with warnings denied, and workspace tests.
- Dockerfile builds a release binary; the entrypoint fixes persistent-volume ownership before dropping privileges to the non-root VESPER user.

## Runtime API in source

- GET / — public service identity.
- GET /health — public health endpoint.
- GET /v1/identity — bearer-token protected.
- GET /v1/status — bearer-token protected.
- GET /v1/capabilities — bearer-token protected.
- GET /v1/market/xlm-usdc — bearer-token protected; reads Stellar Mainnet native XLM / Circle USDC order book and persists an audit event.
- GET /v1/market/xlm-usdc/candles — bearer-token protected; fetches bounded Horizon trade aggregations for 1m/5m/15m/1h/1d/1w and persists normalized records with per-resolution watermarks.
- GET /v1/stellar/assets/scan — bearer-token protected; ingests one bounded page of Stellar asset metadata per request and resumes from a durable cursor.
- GET /v1/stellar/operations/scan — bearer-token protected; initializes at the current Horizon tip and incrementally ingests new global operations with durable cursor checkpoints.
- GET /v1/stellar/liquidity-pools/scan — bearer-token protected; scans one bounded page of liquidity-pool metadata and persists reserve/share/fee/trustline evidence.
- GET /v1/evidence — bearer-token protected; returns recent source-linked observations with event time, ingestion time, schema version, and normalized payload.
- GET /v1/market/xlm-usdc/features — bearer-token protected; derives and persists deterministic returns, realized volatility, drawdown, intrabar range, volume, trade-count, and freshness features from stored candles.
- GET /v1/market/xlm-usdc/analysis — bearer-token protected; produces a descriptive 1h/1d/1w alignment and data-quality assessment with observe-only authority.
- GET /v1/strategies/paper-backtest — bearer-token protected; runs a deterministic 5/20 SMA paper backtest with next-candle execution and explicit fee/slippage assumptions.
- GET /v1/strategies/walk-forward — bearer-token protected; evaluates three chronological out-of-sample folds and persists the report with a live-review gate.
- GET /v1/risk/policy and POST /v1/risk/evaluate — expose provisional fail-closed risk limits and caller-supplied hypothetical checks; neither authorizes transactions.
- GET /v1/wallet/observe — bearer-token protected; reads the account named by `STELLAR_ACCOUNT_PUBLIC_KEY`, persists a source-linked snapshot, and has no signing authority.
- GET /v1/portfolio/observe — bearer-token protected; values the XLM/USDC subset using the live native order book, reports unpriced assets and concentration, and persists the snapshot.
- POST /v1/transactions/intent/validate — bearer-token protected; validates bounded XLM/USDC offer intents against source account, issuer, notional, price deviation, fee, time bounds, expiry, and evidence references. It cannot sign or submit. It also fails closed because current portfolio coverage excludes claimable balances, liquidity-pool positions, and Soroban positions.
- POST /v1/events — bearer-token protected, append-only event record.
- GET /v1/events — bearer-token protected, bounded recent event records.

Set `VESPER_API_TOKEN` directly in the runtime secret manager. When absent, private routes return HTTP 503. Never place the token in GitHub or chat.

## Railway and deployment state

- The previously verified production deployment was commit `20b2205c7fa429e16620437855b1db90baf7cecf`, deployment `07e1f4ec-0305-4093-83e6-adf1be44349c`.
- The later market-data commit `7cc59e0...` was not verified as deployed.
- The user has intentionally disconnected the source/deployment integration to prevent unnecessary deployments. Do not reconnect it or trigger a deployment until explicitly instructed.
- GitHub source changes and CI validation may continue independently of Railway.
- The production runtime must be treated as the older verified version until a deliberate final deployment and health/API verification occur.

## First market-data slice

- Uses public Stellar Horizon order-book data; no API key or wallet credential is required.
- Circle USDC is pinned by issuer address, not ticker alone.
- Returns best bid/ask, midpoint, spread in basis points, returned-level depth, retrieval time, and Horizon ledger header when present.
- Request timeout is bounded at 8 seconds; non-success responses and malformed data fail closed.
- Only the returned top 20 levels are summarized; this is not consolidated cross-venue pricing or a trading signal.
- The implementation is read-only and does not access a wallet, sign, or submit transactions.

## Safety and capability status

- Health, identity metadata, and internal SQLite event log are implemented.
- A live order-book snapshot adapter, bounded historical trade-aggregation adapter, and resumable Stellar asset catalogue scanner are implemented in source. Candle retrieval persists normalized OHLCV-like records and per-resolution checkpoints; asset metadata is upserted with a durable paging cursor. Both feeds atomically write versioned source-linked evidence records. A deterministic feature engine reads the latest bounded candle window and persists derived feature snapshots with provenance. A multi-timeframe descriptive analysis combines 1h/1d/1w features, flags stale/incomplete data and drawdown, and persists the analysis; it emits no trade signal. A versioned 5/20 SMA paper backtest is available with next-candle execution, fee/slippage assumptions, drawdown and separate realized/unrealized P&L; it cannot execute trades. Every report includes a strategy gate that blocks live review until sufficient sample size, drawdown, out-of-sample validation, and signer security review are complete. A three-fold walk-forward evaluator now reports per-fold return, drawdown, realized P&L, fees, and open-position state; live execution remains disabled. A provisional risk policy checks notional, aggregate exposure, daily loss, drawdown, spread, slippage, data freshness, and kill-switch state; evaluation inputs are caller-supplied and cannot authorize a transaction. A global operations scanner now ingests new operations incrementally from the current Horizon tip. Full historical backfill, advanced liquidity-pool flow analytics, cross-venue prices, and research/evidence synthesis are not yet implemented.
- Public-key-only wallet observation and partial-aware XLM/USDC portfolio valuation are implemented in source but await production verification. Other assets remain explicitly unpriced. Transaction intent validation is implemented in source and audit-logged, but it does not sign or submit. The isolated signer design is documented separately; no signer binary, secret ingestion, signing, or transaction submission is implemented. Wallet signing, trade execution, autonomous scheduling, and external side-effecting actions remain unavailable or locked.
- No wallet key, seed phrase, signing secret, or API token is stored in GitHub.
- Authenticated event persistence against production has not been independently exercised using the secret token.

## Not implemented or not verified

The bounded historical OHLCV-like candle pipeline is implemented in source but awaits fresh CI and production verification. Stellar network-wide scanning, wallet adapter, live portfolio/risk engine, live trading engine, strategy evaluation loop, cognitive model, LLM provider, semantic memory, and autonomous scheduler are not yet implemented. A single wallet secret is not sufficient to safely activate trading; explicit risk limits, transaction construction checks, isolated signing, replay protection, idempotency, and a kill switch must be implemented and verified first.

## Next priorities

1. Add route-level integration tests and reproducible dependency locking.
2. Verify candle pagination, late-update overlap, and watermark recovery under CI.
3. Build a normalized Stellar evidence store and incremental public-network scanner.
4. Build evidence-backed scenario analysis, feature calibration, and risk/portfolio controls.
5. Implement paper trading and forward evaluation before any live execution.
6. Implement isolated wallet observation and transaction signing behind independent policy gates.
7. Add an explicit operator-controlled activation checklist; the wallet secret must be the final credential step, not the only safety control.


## Global kill switch

The server-side global kill switch is active by default. Only the exact case-insensitive value `false` in `VESPER_KILL_SWITCH` disables it. Caller-supplied risk input cannot override the server-side state. Transaction intent validation fails closed while the switch is active.


## Reproducible builds

CI generates Cargo.lock on first run, commits it to the PR branch, and runs Clippy/tests with --locked. The Docker release build also uses --locked.

## Live Railway state (2026-12-25)

- Production service: agent-vesper, reported Online by Railway.
- Latest successful deployment: a9fbc429-132b-4bc5-8612-6963c39c0ff9, running commit 7cc59e0cad8ec27073a49e037f4a87764362538d.
- Public domain: agent-vesper-production.up.railway.app (port 8080).
- Railway source integration is disconnected (service source is null); GitHub merges do not automatically deploy the newer code.
- The current GitHub main branch is ahead of the deployed commit. The new scanners, walk-forward analysis, portfolio observation, transaction-intent validator, and global kill switch are not in Production yet.
- Railway variable names currently include STELLAR_ACCOUNT_PUBLIC_KEY, STELLAR_HORIZON_URL, STELLAR_NETWORK, and VESPER_API_TOKEN. Values remain redacted and were not read.
- VESPER_KILL_SWITCH is not currently configured; the new runtime therefore defaults it to active. VESPER_SIGNING_SECRET is not configured.
- Direct HTTP verification was not possible from the execution environment; deployment status is based on Railway's service/deployment state, not a direct /health request.


## Cognitive foundation integration (2026-12-31)

- A clean integration branch `vesper/cognition-integration` was created from current `main`; no changes were made to `main` or Railway.
- The provenance-aware cognitive knowledge and experience engine from `vesper/cognitive-knowledge-engine` has been ported onto the current mainline architecture in this branch.
- Implemented in branch source: versioned semantic knowledge ingestion, deterministic chunking and lexical retrieval, episodic experience memory, Skill-candidate retrieval, authenticated cognition APIs, and capability reporting.
- Endpoints: `POST /v1/cognition/knowledge`, `POST /v1/cognition/recall`, `POST /v1/cognition/experiences`, and `GET /v1/cognition/metrics`.
- Authority remains context/recommendation only. The cognition engine cannot execute or enable Skills, change risk controls, sign, submit, trade, or mutate wallets.
- Financial experience learning remains rejected pending authoritative reconciliation of realized outcomes.
- The existing cognitive implementation's latest branch CI passed before porting. Fresh CI for `vesper/cognition-integration` is the next required gate; this feature is not production-verified.
- See `docs/COGNITIVE_ENGINE.md` and `docs/COGNITIVE_INTEGRATION_REVIEW.md` for contracts and residual gaps.
