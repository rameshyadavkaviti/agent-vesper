# VESPER Security Review — Signer and Skill Boundary

Review scope: PR #7 isolated signer and the initial built-in Skill registry/runtime.

## Protected assets
- Stellar signing secret and signer process memory.
- Mainnet transaction authorization and account sequence.
- SQLite operational/evidence state and Skill idempotency records.
- API bearer token and control-plane operations.

## Process and authority boundaries
1. Rust runtime does not receive the signing secret. The entrypoint transfers it to an ephemeral file with restrictive ownership/mode, removes the environment variable, and launches the signer under a dedicated OS user with a clean environment.
2. Signer socket is local Unix-domain IPC. Runtime user is granted group access; signer user owns the socket.
3. Signer validates XDR independently and is not a transaction submitter. No submission endpoint is present.
4. Signer only accepts Mainnet envelopes and a narrow XLM/Circle-USDC new-offer operation.
5. The global kill switch defaults active. The runtime also requires fresh, complete portfolio evidence before invoking signing.
6. Skills are compiled Rust handlers selected from a fixed allowlist. Registry data cannot inject code, paths, shell commands, or dynamic libraries.
7. Skills receive JSON input only. No secret, signer client, filesystem handle, network client, or wallet object is passed to the handler contract.
8. All Skill control endpoints use the existing bearer-token authorization.

## Controls implemented
- Mainnet passphrase and source account validation.
- One operation, no pre-existing signatures, no memo, no unsupported preconditions.
- Bounded timebounds, fee, sequence, assets, offer id, notional, and live price deviation.
- Signer socket response timeout and pre-allocation response cap.
- Signer input frame cap, serialized request queue, and idempotent request cache.
- Skill manifest validation, immutable version keys, disabled-by-default registration, allowlisted permissions/handlers, input/output byte caps, persistent idempotency, and SQLite busy timeout.
- No transaction submission capability.

## Findings and residual risk
- **Signer CI is green for the current implementation.** A fresh run completed Clippy, all 27 Rust tests, all 3 Node signer tests, and the optimized release build successfully. The previous Node CI failure surfaced as an amount/price comparison mismatch before the notional-limit assertion. Comparison now normalizes amount to Stellar stroops and price to 1e-8 units before matching. The fresh CI run passed all three signer tests, including the excessive-notional and stale-price rejection test.
- **Signer idempotency cache is process-local.** Rust evidence records signed intent/hash, but the signer cache itself does not survive restart. Do not retry signing blindly after an uncertain response. Durable signer-side idempotency and reconciliation are required before enabling signing in production.
- **Signer lifecycle supervision is basic.** A signer exit should fail closed because socket requests fail, but restart policy and readiness monitoring should be validated in the deployment environment.
- **Skill timeout is cooperative.** It checks elapsed time after the built-in handler returns; it cannot preempt a blocking handler. Current `core.ping` is bounded and trivial. Do not add blocking or untrusted handlers until cancellable execution or process isolation exists.
- **Skill schema validation is intentionally narrow.** Only the object contract is accepted. Do not treat this as general JSON Schema enforcement.
- **Global Skill concurrency quotas are not yet implemented.** Keep handlers small; add a bounded scheduler/semaphore before introducing expensive work.
- **SQLite execution persistence and registry share the runtime database.** Backups and migration/recovery procedures must include these tables.

## Activation posture
Signing and transaction submission remain disabled. No wallet secret is required for Skill registry/runtime tests. No Testnet transaction is required; synthetic XDR fixtures and read-only Mainnet data are the validation basis. A green CI run and an explicit security sign-off are mandatory before any future signer activation.


## Dependency audit verification
A fresh CI dependency audit after overriding the transitive Axios dependency to 1.23.0 reported `found 0 vulnerabilities`. The signer lockfile is committed. This resolves the two high-severity findings previously reported against Axios 1.20.0.
