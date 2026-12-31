# VESPER Skill Architecture

Status: initial implemented contract, Mainnet-first runtime.

## Design goals
Skills extend VESPER through explicit, versioned capabilities. They are not arbitrary code plugins. The initial runtime executes only compiled, allowlisted Rust handlers. No uploaded script, shell command, WASM module, dynamic library, or remote executable is loaded.

## Trust boundaries
- The authenticated Rust API is the control plane.
- The registry stores immutable (skill_id, version) manifests in the existing SQLite database.
- The runtime validates manifest, enabled state, input size, permission set, idempotency key, handler allowlist, and resource limits before dispatch.
- Skill handlers execute inside the Rust runtime process with no direct access to environment secrets, signer process, signing socket, or wallet material.
- No Skill can sign or submit a Stellar transaction. Transaction authority remains in the separate signer and existing transaction/risk gates.
- Permitted capability remains `core.read`. Compiled handlers include `core.ping` and `reasoning.assess`; the latter validates caller-supplied structured reasoning records and has no external data, filesystem, signer, or transaction access.

## Manifest contract
A manifest is JSON with:
- `id`: stable lowercase identifier.
- `version`: numeric MAJOR.MINOR.PATCH.
- `name`, `description`: bounded metadata.
- `handler`: compiled handler identifier; never a user-supplied path or code.
- `permissions`: explicit allowlisted capability names.
- `input_schema`, `output_schema`: schema contract. Initial implementation accepts the conservative object-only contract.
- `timeout_ms`, `max_input_bytes`, `max_output_bytes`: bounded resource declarations.

A version is immutable. Re-registering an existing (id, version) fails. New versions are separate records and begin disabled. Enablement is explicit and version-specific.

## Registry and lifecycle
1. Register a validated manifest.
2. Review and test its handler and permissions in source control.
3. Enable the exact version explicitly through the authenticated control API.
4. Execute by exact skill id and version.
5. Disable the version when needed. Disabled versions cannot execute.

Registry state and execution idempotency records persist in SQLite. An idempotency key is globally unique; replay with identical input returns the recorded result, while reuse with different input is rejected.

## Runtime contract
- Inputs must be JSON objects and within the manifest and global byte limits.
- Dispatch uses a fixed allowlist; unknown handlers fail closed.
- The handler has a declared timeout. The runtime checks elapsed time and bounds input/output. This is a cooperative in-process bound, not an OS-level CPU or memory sandbox; handlers must remain small and non-blocking.
- Errors are structured API failures and do not silently fall through to another handler.
- Execution records are persisted before success is returned.
- No arbitrary network access, filesystem access, subprocess creation, or transaction capability is provided to handlers by this API.

## API
All endpoints require the existing bearer-token authorization:
- `GET /v1/skills` — list registered versions and enablement.
- `POST /v1/skills` — register a manifest; newly registered versions are disabled.
- `POST /v1/skills/enable` — enable or disable one exact version.
- `POST /v1/skills/execute` — execute one enabled version with an idempotency key and JSON input.
- `GET /v1/skills/discovery` — report durable GitHub discovery state and the latest active Skill specifications.
- `POST /v1/skills/discovery` — trigger an authenticated immediate sync. The runtime also polls every five minutes.
- `GET /panel` — small live monitoring page for discovery state and manual synchronization.

## GitHub discovery boundary

Configure `VESPER_SKILL_REPOSITORY` and `VESPER_SKILL_BRANCH` (defaults: `rameshyadavkaviti/agent-vesper`, `main`). The service reads `skills/**/SKILL.md` from the GitHub tree, uses Git blob SHAs as content hashes, retrieves source text at the observed commit, and stores versions/checkpoint in SQLite. Retries are safe: versions are unique by path and blob SHA, and the checkpoint advances only after the scan completes. Removed and renamed paths are marked inactive; historical content remains.

The parser extracts headings and bounded bullet content as untrusted knowledge. It flags a small set of explicit prompt-injection/secret/execution markers and reports all discovered Skills as pending review or quarantined. This is a conservative filter, not a proof of safety or a complete semantic understanding. GitHub content never creates a handler, permission, Agent assignment, or executable capability. Only compiled allowlisted handlers can run. Agent orchestration and real-Agent decision traces are not present in the current repository, so the panel reports that boundary instead of fabricating integration.

## Shadow decision cycle

The current deterministic shadow worker polls the live XLM/USDC order book and public account balances every five minutes, incrementally refreshes hourly trade aggregations, computes a 5/20 candidate and three-fold walk-forward metrics (with stated 10 bps fee and 5 bps slippage assumptions), retrieves bounded cognition context, applies freshness/spread/kill-switch/policy checks, and persists the resulting abstention with its inputs and exact strategy/risk versions. Partial wallet coverage is explicitly recorded and blocks any future promotion. Authenticated controls can pause/resume it, request a cycle, and query persisted history. It deliberately cannot form or submit a transaction. It is an initial measurable decision loop, not proof of a learned Skill, independent forecasting edge, paper P/L, or live Agent integration.

## Current limitations and expansion gates
- `core.ping` is a safe runtime probe. `reasoning.assess` is an analysis-only structured-record assessor; it does not generate hypotheses, retrieve evidence, validate a source on the network, perform domain arithmetic, or establish that a caller's verification was truly independent. It is not a market signal or trading skill.
- JSON Schema support is intentionally narrow; the current contract is object-only rather than a general schema interpreter.
- Timeout enforcement is cooperative and cannot preempt a blocking Rust handler. Future handlers must be async/cancellable or isolated in a separately supervised process before using long-running or untrusted workloads.
- A process-wide cap of four concurrent executions and 64 KiB input/output caps are implemented. This is not a hard memory quota; do not add memory-intensive handlers until process isolation and OS-level limits exist.
- Skills do not receive wallet secrets, signer access, or transaction submission authority.
- Mainnet data access must be read-only unless a separately reviewed capability is introduced. Testnet is not a prerequisite for this architecture.

## Reasoning Skill v1.0.0

The compiled `reasoning.assess` handler accepts a bounded, structured decision record and deterministically checks its dependency graph, evidence references, alternative hypotheses, reported contradictions, stated confidence/calibration status, independent-verification metadata, failure modes, and invalidation conditions. High and critical risk records fail closed when core requirements are missing or evidence is stale, unknown, or marked unverified. A passing result means only `accepted_for_review`; it grants no risk-policy or transaction authority. See [REASONING_SKILL.md](REASONING_SKILL.md) for the contract, research limits, and evaluation plan.

## Required tests
Manifest validation, immutable version uniqueness, disabled-by-default behavior, enable/disable, exact version selection, permission/handler denial, input/output bounds, timeout behavior, concurrency saturation, persistent idempotency, conflicting idempotency reuse, authorization, and API error mapping.
