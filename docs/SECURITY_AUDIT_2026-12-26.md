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


## Independent security audit — 2026-12-26

Audit base: main commit `ecb072f2b847090300c0f325a30bfe72db0da35e`.
Scope: HTTP API, Horizon trust boundary, isolated signer, Skill runtime, CI permissions, SQLite and transaction gate. No secrets were accessed. No transactions were signed or broadcast during this review.

### Findings

#### HIGH — Untrusted Horizon endpoint can influence signer decisions
**Evidence:** The signer accepted `STELLAR_HORIZON_URL` from its environment and used it for both live order-book pricing and account sequence retrieval. The Rust runtime independently accepted the same environment setting. A substituted Horizon endpoint could return attacker-chosen prices or sequence values and influence whether a transaction envelope passed signer-side checks. HTTPS alone is insufficient without origin restriction.

**Remediation implemented on the security branch:** Restrict Rust and Node signer configuration to the canonical Stellar Horizon HTTPS hostnames, reject userinfo, ports, paths, query strings and fragments, and validate before network access. Add Rust URL-validation tests and a signer-startup regression test that rejects a deceptive hostname before opening the signer socket.

**Verification:** Pending branch CI. Do not mark resolved until GitHub Actions passes.

#### HIGH — Signer process has no durable idempotency/reconciliation
**Evidence:** The signer caches intent ID to XDR digest and signed response in an in-memory `Map` only. Restart clears that cache. The runtime persists signed transaction evidence only after receiving the signer response. A process crash or IPC timeout after signing but before the runtime records the response can result in an ambiguous retry that signs a new envelope or repeats a sequence. The API does not broadcast, but duplicate signatures and audit ambiguity remain.

**Impact:** Ambiguous signer outcomes, duplicate signing, incomplete audit chain, and unsafe future execution integration.

**Remediation required:** Durable signer-side idempotency written before returning the signature, atomic intent-state transitions (received/validated/signed), and recovery lookup by intent ID and transaction hash. Keep signing disabled until this is proven by crash/restart tests.

#### HIGH — API authorization is bearer-token-only with no per-operation authorization scope
**Evidence:** All private routes share a single `VESPER_API_TOKEN`. The same principal can register, enable, and execute Skills; access portfolio observations; and invoke the signing endpoint when runtime gates allow it. No distinct privilege boundary, operator role, scoped capability, or request-bound approval token is visible in the reviewed API handlers.

**Impact:** Any compromise of the single API token grants broad control-plane authority, including the ability to enable and execute every currently allowlisted Skill and to request signer operations if later safety gates are relaxed.

**Remediation required:** Introduce separate read, Skill-admin, Skill-execution, and signer-approval scopes; signer requests must additionally require a short-lived, single-use authorization artifact bound to the exact intent digest and source account. Maintain fail-closed defaults.

#### MEDIUM — CI workflow grants unnecessary write permission and executes PR-controlled code with write credentials
**Evidence:** Workflow declares global `contents: read`, then elevates the quality job to `contents: write`; checkout uses `persist-credentials: true`, and the workflow executes build/test code from the PR head. The job also fetches and pushes generated lockfile changes from the PR branch. A malicious or compromised PR could execute code in a job carrying a write-capable token.

**Impact:** A contributor-controlled build or test script could exfiltrate or misuse the job token to modify repository contents.

**Remediation required:** Split untrusted PR validation into a read-only job with `persist-credentials: false`; if generated lockfile commits remain necessary, move them to a separately gated trusted workflow using minimal write permissions and only after validation. Prefer committed lockfiles and eliminate CI pushes.

#### MEDIUM — Runtime accepts configurable Horizon origins outside canonical policy (addressed on security branch)
**Evidence:** `MarketClient::new` accepted arbitrary URL strings; its pagination check only compared the returned next-link scheme and host against the configured base, not whether the base itself was trusted. This enabled the HIGH signer data-integrity issue above.

**Remediation:** See HIGH finding and branch changes. This sub-finding is tracked with that remediation.

#### MEDIUM — Public health surface and network binding need deployment-level ingress validation
**Evidence:** `/health`, `/`, and all private APIs share one Axum listener bound to `0.0.0.0`. Authentication is handler-level for private routes; the repository does not establish an ingress policy or prove TLS termination, rate limiting, or network isolation.

**Impact:** Deployment misconfiguration could expose service metadata, enable credential stuffing against the bearer-token boundary, or expose the service over an unintended network path.

**Remediation required:** Verify Railway/service ingress, TLS, rate limits, trusted proxy headers, and private-network rules. Add application-level rate limits for authentication failures and resource-intensive Skill endpoints where appropriate.

#### MEDIUM — Signing route has a non-atomic policy-to-signing flow
**Evidence:** The Rust signing route evaluates a market snapshot, validates an intent, checks fresh evidence, then separately invokes the signer. Portfolio completeness is not recomputed as part of this request's transaction envelope, while README/security text describes complete portfolio evidence as a blocking condition. No immutable approval digest linking risk result, portfolio snapshot, and exact XDR is evident in the request contract.

**Impact:** Time-of-check/time-of-use drift and gaps between risk assessment, portfolio evidence, and signed transaction constraints.

**Remediation required:** Require a fresh portfolio snapshot and atomically bind all risk/market/evidence versions to the XDR digest. The signer must enforce the same policy, not accept a generic caller-generated intent summary.

#### MEDIUM — Signer shutdown and socket lifecycle do not demonstrate robust supervision
**Evidence:** Node signer starts in the background from the entrypoint. The shell uses `exec` for the Rust runtime without a supervisor to reap/restart the signer or propagate its exit status. Socket cleanup and permissions exist, but no readiness handshake gate prevents runtime startup from reporting healthy while signer initialization is incomplete.

**Impact:** Partial-start states and degraded signing availability can be difficult to detect. Current failure is mostly closed because IPC errors reject signing, but operational state can be misleading.

**Remediation required:** Add explicit signer readiness/liveness reporting, supervised child lifecycle, bounded restart policy, and tests for signer termination and socket recreation. Do not auto-restart across ambiguous signing outcomes until durable idempotency exists.

#### LOW — CI dependency audit does not fail the workflow on findings
**Evidence:** The audit step uses `|| true` and only prints the vulnerability object.

**Impact:** A future vulnerable signer dependency can pass the required workflow unnoticed.

**Remediation required:** Make audit policy explicit and fail on HIGH/CRITICAL vulnerabilities; retain artifact output for triage.

### Security-branch implementation notes

- Branch: `security/mainnet-hardening`
- The Horizon-origin restrictions and regression tests are isolated from `main`.
- Signing remains disabled by the default kill switch and no transaction submission capability exists.
- No live secrets, wallets, or credentials were accessed or changed.


### Additional lower-severity control corrections implemented on the security branch

#### MEDIUM — Skill idempotency key was not bound to the Skill identity
**Evidence:** The SQLite replay lookup selected by idempotency key alone and compared only the serialized input. A caller could reuse a successful key with a different Skill ID/version and receive the previously stored result labelled as the new requested Skill.

**Remediation implemented:** Replay now requires an exact match on Skill ID, version, and canonical serialized input. A collision across identity/version or input is rejected. Skill identity and version lengths are validated before the lookup.

**Verification:** Pending branch CI.
