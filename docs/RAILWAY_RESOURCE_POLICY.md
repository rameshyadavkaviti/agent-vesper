# Railway Resource Policy

**Status:** Accepted for the initial live-intelligence and paper-trading phase  
**Date:** 2026-12-26  
**Scope:** VESPER application runtime and its read-only intelligence / simulated-trading dashboard  
**Source of truth:** `main`

## Decision

Keep the initial Railway runtime deliberately small. Start with a **512 MB RAM budget** for the application service, provided the selected Railway plan supports it. Treat **1 GB as the next capacity step**, not as a requirement to provision immediately.

These are initial sizing targets, not measured consumption or a guarantee that the current production deployment fits. The Rust/Axum runtime and SQLite persistence are expected to be relatively lightweight, but actual memory use must be measured under representative load before considering the sizing validated.

## Workload boundaries

The initial dashboard and paper-trading phase must:

- Reuse the existing Rust runtime and SQLite operational persistence where appropriate.
- Keep market-data requests, scans, API responses, and in-memory caches bounded.
- Persist durable history rather than retaining unbounded event or candle collections in RAM.
- Use pagination and bounded query windows for dashboard history.
- Keep paper trading strictly simulated; this decision grants no signing, transaction submission, or live-trading authority.
- Avoid colocating large language models, embedding models, bulk historical backfills, or heavy social-data processing in the application process.
- Move future resource-intensive ingestion or analysis into separately sized workers/services only when workload measurements justify the added operational cost.

## Capacity and scaling policy

1. Begin testing at 512 MB.
2. Measure idle, normal, peak, and restart/recovery memory use with representative market ingestion, dashboard polling, and paper-trading workloads.
3. Treat sustained memory above 70% of the service limit, repeated peaks above 85%, OOM events, or restart loops as signals to profile and optimize first, then consider moving to 1 GB.
4. Do not scale based on estimates alone. Record observed memory, CPU, request rate, database size, and workload conditions with each capacity decision.
5. Reassess the policy when social-data ingestion, longer historical windows, additional concurrent strategies, or background workers are introduced.

## Operational constraints

- No Railway deployment, plan change, service resize, or source reconnection is authorized by this decision.
- The existing intentional Railway source disconnection remains unchanged.
- Resource sizing must not weaken authentication, kill-switch behavior, data bounds, or transaction safety controls.

## Validation required

Before calling this policy production-validated, capture and document:

- Actual Railway memory and CPU metrics at idle and under representative peak load.
- Dashboard/API latency and error rates during that load.
- SQLite growth and query behavior over a representative retention window.
- Restart/OOM behavior and recovery correctness.

Until those measurements exist, 512 MB is a conservative starting target for a lean first phase, not a verified capacity claim.
