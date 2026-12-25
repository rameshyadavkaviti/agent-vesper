# VESPER Project Status

**Last assessed:** 2026-12-25 (UTC)  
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
- GET /v1/market/xlm-usdc — bearer-token protected; reads Stellar Mainnet native XLM / Circle USDC order book and persists an audit event.\n- GET /v1/market/xlm-usdc/candles — bearer-token protected; fetches bounded Horizon trade aggregations for 1m/5m/15m/1h/1d/1w and persists normalized records with per-resolution watermarks.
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
- A live order-book snapshot adapter and bounded historical trade-aggregation adapter are implemented in source. Candle retrieval persists normalized OHLCV-like records and per-resolution checkpoints; cross-venue prices, on-chain activity analytics, and research/evidence synthesis are not yet implemented.
- Wallet observation, wallet signing, trade execution, autonomous scheduling, and external side-effecting actions remain unavailable or locked.
- No wallet key, seed phrase, signing secret, or API token is stored in GitHub.
- Authenticated event persistence against production has not been independently exercised using the secret token.

## Not implemented or not verified

No historical OHLCV pipeline, Stellar network scanner, wallet adapter, portfolio/risk engine, trading engine, strategy evaluation loop, cognitive model, LLM provider, semantic memory, or autonomous scheduler is claimed as implemented. A single wallet secret is not sufficient to safely activate trading; explicit risk limits, transaction construction checks, isolated signing, replay protection, idempotency, and a kill switch must be implemented and verified first.

## Next priorities

1. Strengthen market-data validation and configuration, without deploying.
2. Add historical OHLCV retrieval and bounded incremental persistence for all supported analysis horizons.
3. Add route-level integration tests and reproducible dependency locking.
4. Build a normalized Stellar evidence store and incremental public-network scanner.
5. Build market feature extraction, evidence-backed analysis, and risk/portfolio controls.
6. Implement paper trading and forward evaluation before any live execution.
7. Implement isolated wallet observation and transaction signing behind independent policy gates.
8. Add an explicit operator-controlled activation checklist; the wallet secret must be the final credential step, not the only safety control.
