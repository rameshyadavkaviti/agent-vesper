# VESPER Project Status

**Last assessed:** 2026-12-25 (UTC)  
**Repository:** rameshyadavkaviti/agent-vesper  
**Default branch:** main  
**Status:** Rust runtime operational on Railway; first read-only Stellar Mainnet XLM/USDC order-book slice implemented, deployment verification pending.

## Verified repository state

- Stable Rust is the production implementation language (ADR-007).
- The production HTTP runtime uses Tokio and Axum.
- Private API routes use fail-closed bearer-token authentication.
- SQLite operational event persistence is retained; database work runs in blocking tasks outside async request workers.
- Python, FastAPI, Uvicorn, and their runtime/test dependencies have been removed from the repository.
- GitHub Actions run 9 (commit `20b2205c7fa429e16620437855b1db90baf7cecf`) completed successfully: Rust formatting, Clippy with warnings denied, and workspace tests.
- Dockerfile builds a release binary; the entrypoint fixes persistent-volume ownership before dropping privileges to the non-root VESPER user.

## Runtime API

- GET / — public service identity.
- GET /health — public health endpoint.
- GET /v1/identity — bearer-token protected.
- GET /v1/status — bearer-token protected.
- GET /v1/capabilities — bearer-token protected.
- GET /v1/market/xlm-usdc — bearer-token protected; reads the Stellar Mainnet native XLM / Circle USDC order book and persists an audit event.
- POST /v1/events — bearer-token protected, append-only event record.
- GET /v1/events — bearer-token protected, bounded recent event records.

Set `VESPER_API_TOKEN` directly in Railway. When absent, private routes return HTTP 503. Never place the token in GitHub or chat.

## Railway production — verified

- **Project:** agent-vesper
- **Environment:** production
- **Service:** agent-vesper
- **Region:** iad
- **Deployed commit:** `20b2205c7fa429e16620437855b1db90baf7cecf`
- **Deployment:** `07e1f4ec-0305-4093-83e6-adf1be44349c` — SUCCESS
- **Runtime:** Rust binary in Docker image, 1/1 replica running, zero current warnings or critical notifications.
- **Public domain:** https://agent-vesper-production.up.railway.app
- **Health verifier:** VERIFIED — GET /health returned HTTP 200 in 185 ms.
- **Persistent storage:** existing 500 MB Railway volume remains mounted at /data.
- **Build:** Dockerfile builder, with watch patterns covering Cargo.toml, rust-toolchain.toml, Dockerfile, src/**, and .railway/**.

The first Rust deployment exposed a permissions mismatch on the existing mounted volume. The container entrypoint now repairs /data ownership at startup and then runs the service as the unprivileged VESPER user. The subsequent production deployment passed its health check.

## First market-data slice

- Uses the public Stellar Horizon order-book endpoint; no API key or wallet credential is required.
- Circle USDC is pinned by its Stellar issuer address, not ticker alone.
- Returns best bid/ask, midpoint, spread in basis points, returned-level depth, retrieval time, and Horizon ledger header when present.
- Request timeout is bounded at 8 seconds; non-success responses and malformed data fail closed.
- Only the returned top 20 levels are summarized; this is not consolidated cross-venue pricing or a trading signal.
- No transaction submission, signing, or wallet access is introduced.

## Safety and capability status

- Health, identity metadata, and internal SQLite event log are implemented.
- Research, market data, Stellar reads, wallet observation, skill ingestion, and scheduling remain disabled.
- Wallet signing, trade execution, and external side-effecting actions remain locked.
- No wallet is connected; no seed phrase, private key, signing secret, or API token is stored in GitHub.
- Declaring a capability does not grant authority. Financial or irreversible actions require separate transaction-specific approval.

## Not implemented or not verified

No cognitive model, LLM provider, semantic memory, market data pipeline, Stellar scanner, wallet adapter, portfolio/risk engine, trading engine, or autonomous scheduler is claimed as implemented. Authenticated event persistence against the production API has not yet been independently exercised using the secret token.

## Next priorities

1. Add integration tests for all HTTP routes, including authorization and malformed payloads.
2. Add a committed Cargo.lock and enforce reproducible dependency resolution.
3. Verify authenticated event write/read persistence against the production service without exposing the token.
4. Verify the deployed XLM/USDC endpoint against live Mainnet data and add authenticated HTTP integration tests.
5. Keep signing and trade execution locked until independently tested authority and risk controls exist.
