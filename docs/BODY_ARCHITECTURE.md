# VESPER Runtime Body — Initial Implementation

**Status: IMPLEMENTED IN REPOSITORY; deployment verification pending.**

## Scope

This first body is a deliberately small, security-first service hosted by Railway. It provides a process identity, health endpoint, authenticated control API, explicit capability inventory, and durable append-only operational event log. It is not yet a cognitive model, trading system, Stellar wallet, or skill-ingestion engine.

## Runtime components

- **Railway service:** persistent API process, deployment lifecycle, health checks, and environment configuration.
- **SQLite event store:** operational records on a Railway volume mounted at `/data`.
- **API authentication:** bearer token from `VESPER_API_TOKEN`; private endpoints fail closed when it is missing.
- **Capability registry:** distinguishes available runtime functions from planned/locked integrations. Financial signing and execution remain disabled.
- **Health endpoint:** `/health`, intentionally public and non-sensitive.

## API surface

| Method | Path | Access | Purpose |
|---|---|---|---|
| GET | `/` | Public | Minimal service identity |
| GET | `/health` | Public | Railway health check |
| GET | `/v1/identity` | Bearer token | VESPER identity |
| GET | `/v1/status` | Bearer token | Runtime and capability status |
| GET | `/v1/capabilities` | Bearer token | Capability registry |
| POST | `/v1/events` | Bearer token | Append an operational event |
| GET | `/v1/events` | Bearer token | Read recent operational events |

Interactive API documentation is disabled in this initial public deployment. The API does not accept wallet secrets, private keys, seed phrases, or arbitrary event metadata.

## Environment variables to configure in Railway

| Variable | Required | Purpose |
|---|---|---|
| `VESPER_API_TOKEN` | Yes, before using `/v1/*` | Long random bearer token; create and enter it directly in Railway |
| `VESPER_DATA_DIR` | No (set to `/data`) | Persistent database directory |
| `VESPER_SERVICE_NAME` | No | Display name |
| `VESPER_LOG_LEVEL` | No | Runtime log level |

Never put the bearer token or wallet signing material in GitHub, chat, logs, or source code. No wallet credentials are needed for this first deployment.

## Safety model

- All financial execution and wallet-signing capabilities are disabled.
- A capability being declared does not grant authority to use it.
- The service cannot submit transactions or move assets.
- Future wallet connectivity should begin with read-only public/account data. Signing must be a separate component with strict limits and transaction-specific approval.
- The service stores operational event summaries only; it is not a general-purpose secret store or raw market-data warehouse.

## Verification gates

Before declaring the body operational, verify:
1. Railway build and deployment succeed from the GitHub `main` branch.
2. `/health` returns HTTP 200.
3. Authenticated `/v1/status` and `/v1/capabilities` work after `VESPER_API_TOKEN` is configured.
4. Unauthenticated private API requests are rejected.
5. Event records survive a redeployment using the persistent volume.
6. Financial capabilities remain locked.

## Next stages

1. Add automated CI and dependency/security scanning.
2. Add a validated GitHub skill registry and isolated skill evaluation pipeline.
3. Add structured persistent knowledge and evidence records.
4. Add read-only market and Stellar data adapters.
5. Add simulation, backtesting, paper trading, and shadow evaluation.
6. Consider wallet and execution integration only after risk controls and explicit approval workflows are independently tested.
