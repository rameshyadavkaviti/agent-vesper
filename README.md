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
- Structured logs and explicit capability/authority reporting.
- No wallet keys, seed phrases, signing, trading, or external financial side effects.

| Method | Path | Access |
|---|---|---|
| GET | `/` | Public |
| GET | `/health` | Public |
| GET | `/v1/identity` | Bearer token |
| GET | `/v1/status` | Bearer token |
| GET | `/v1/capabilities` | Bearer token |
| GET | `/v1/market/xlm-usdc` | Bearer token |
| POST | `/v1/events` | Bearer token |
| GET | `/v1/events?limit=50` | Bearer token |

Set `VESPER_API_TOKEN` directly in Railway secrets. Never commit or share it. Without it, private routes return HTTP 503.

## Configuration
- `PORT` (default 8080)
- `VESPER_API_TOKEN` (required for private API routes)
- `VESPER_DATA_DIR` (default `/data`)
- `STELLAR_NETWORK` (default `mainnet`; this runtime currently rejects other networks)\n- `STELLAR_HORIZON_URL` (default `https://horizon.stellar.org`; preferred)\n- `VESPER_HORIZON_URL` (deprecated compatibility fallback)
- `VESPER_SERVICE_NAME` (default `VESPER`)
- `RUST_LOG` (default `info`)

## Development
Requires stable Rust.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo run
```

## Safety and status
Research, market-data ingestion, Stellar public-data adapters, evidence synthesis, risk analysis, and adaptive evaluation remain planned until implemented and verified. Wallet signing, trading, transfers, and irreversible actions remain locked behind separate transaction-specific authorization. Rust is selected for type safety and predictable resource control; it does not replace evidence, testing, or sound decision-making.
