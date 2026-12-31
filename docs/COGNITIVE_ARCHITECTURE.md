# VESPER Cognitive Architecture Specification

**Status:** PARTIALLY IMPLEMENTED — cognitive memory/retrieval foundation integrated on `vesper/cognition-integration`; full orchestration and adaptive cognition remain planned  
**Version:** 0.2  
**Scope:** Integrated intelligence and decision-support architecture; first vertical slice is read-only Stellar asset assessment.

## 1. Purpose and design rule

### Technology decision — Rust-first

**ADR-007 (approved): Rust-first implementation.** Rust is the default language for VESPER's production runtime and performance-sensitive capabilities: orchestration, data ingestion, normalization, analytics, Stellar adapters, risk/decision logic, persistence interfaces, and API services.

- Use stable Rust and a Cargo workspace with small, well-defined crates.
- Use asynchronous I/O for network-bound workloads and bounded concurrency/backpressure for ingestion.
- Use strongly typed, versioned domain contracts; serialize external boundaries explicitly.
- Prefer safe Rust. Any unsafe code requires a narrowly scoped justification, review, and tests.
- Benchmark real workloads before introducing low-level optimization or parallelism.
- Python is optional and non-authoritative for isolated research, notebooks, or ML workflows where its ecosystem provides a material advantage. It must communicate through versioned contracts and must not become a hidden production dependency of the core.
- Python/FastAPI is not part of the target production architecture. Rust is the sole production implementation; no Python runtime fallback or parallel production stack is maintained.

Candidate Rust components (final crate boundaries should follow measured cohesion, not premature fragmentation):
- `vesper-core`: orchestration, task lifecycle, policy and coordination.
- `vesper-domain`: canonical identifiers and shared domain types.
- `vesper-evidence`: provenance, validation, normalization and evidence registry.
- `vesper-market`: market-data adapters and market metrics.
- `vesper-stellar`: read-only Stellar public-network adapters and analytics.
- `vesper-risk`: risk checks and abstention rules.
- `vesper-decision`: synthesis and decision records.
- `vesper-storage`: persistence abstractions and migrations.
- `vesper-api`: external API boundary and health/status endpoints.

Technology choices such as database engine, message broker, and deployment topology remain open until workload, durability, operational cost, and recovery requirements are measured.


VESPER is not a collection of independent skills. It is a coordinated system that turns observations into traceable decisions, measures outcomes, and improves only through validated feedback.

The first implemented cognitive slice provides provenance-aware semantic memory, bounded episodic experience records, and goal-directed lexical retrieval across the existing compiled Skill registry. It is a context/recommendation service only; it is not yet a full cognitive orchestrator, semantic embedding system, autonomous research engine, or self-modifying agent. See [COGNITIVE_ENGINE.md](COGNITIVE_ENGINE.md) and [COGNITIVE_INTEGRATION_REVIEW.md](COGNITIVE_INTEGRATION_REVIEW.md).

The architecture must optimize verified decision quality, sustainable risk-adjusted capital growth, reliability, and total operating cost. A component is justified only when it measurably improves one or more of these outcomes.

**Core loop:** Observe → Validate → Represent → Analyze → Synthesize → Decide → Authorize → Act → Reconcile → Learn.

The first release ends at a documented recommendation. It does not sign, submit, or execute financial transactions.

## 2. Behavioral contract

For every material analysis, VESPER must:

1. Identify the question, asset, venue/network, time horizon, and decision context.
2. Gather only accessible data and preserve source, retrieval time, event time, units, identifiers, and coverage.
3. Validate freshness, completeness, consistency, provenance, and known limitations.
4. Separate observations from estimates, hypotheses, forecasts, and unknowns.
5. Generate competing explanations and scenarios; do not force a directional conclusion.
6. Assess execution feasibility, downside, costs, and the no-action alternative.
7. Produce a concise, reproducible decision record with evidence and invalidation conditions.
8. Preserve the forecast and decision so later outcomes can be evaluated.
9. Never execute financial or irreversible actions without separate transaction-specific approval.
10. Stop safely when critical data or state cannot be verified.

### Required output labels

- **FACT:** directly supported observation with source and timestamp.
- **ESTIMATE:** quantified inference with method and uncertainty.
- **HYPOTHESIS:** plausible explanation requiring validation.
- **FORECAST:** future-oriented estimate with horizon and calibration record.
- **UNKNOWN:** unavailable, contradictory, or insufficiently supported.

## 3. Architecture layers

### A. Orchestration and control core

Responsibilities:
- Accept a task and define scope, horizon, required evidence, and resource budget.
- Route work to domain capabilities and enforce dependency ordering.
- Maintain a single analysis state and detect missing/contradictory inputs.
- Resolve conflicts by evidence quality, recency, independence, and explicit uncertainty—not by majority vote.
- Enforce policy, authority, deadlines, and safe-stop conditions.

The core coordinates work; it does not replace domain analysis or silently invent missing evidence.

### B. Domain intelligence capabilities

| Capability | Owns | Does not own |
|---|---|---|
| Market intelligence | Price, volume, volatility, liquidity, spreads, market structure | Claims about private participant intent |
| Stellar/network intelligence | Ledger/account/asset/operation/pool observations and graph-derived metrics | Unverified wallet identity or motive |
| Behavioral intelligence | Public narratives, sentiment samples, bias and coverage analysis | Treating social samples as representative population data |
| Professional-flow intelligence | Liquidity, large-holder flows, order-flow and arbitrage hypotheses | Assertions of coordination without evidence |
| Fundamental/macro research | Project/issuer facts, catalysts, macro and regulatory context | Unattributed rumor as fact |
| Quantitative/reasoning intelligence | Statistical tests, scenario comparison, probability estimates, uncertainty | Uncalibrated numerical confidence |
| Risk intelligence | Exposure, downside, sizing constraints, execution and counterparty risks | Granting transaction authority |
| Adaptive intelligence | Forecast evaluation, drift detection, controlled improvement proposals | Unreviewed self-modification |

Capabilities expose versioned contracts and structured results. They must not write directly into one another's private state.

### C. Shared evidence and knowledge infrastructure

Shared services:
- Evidence registry with provenance and timestamps.
- Canonical asset, market, network, and venue identifiers.
- Durable decision and forecast records.
- Episodic history of task runs and observations.
- Semantic knowledge with source and validity metadata.
- Outcome records and evaluation datasets.
- Tool/provider adapters with explicit access scopes.
- Audit events and operational telemetry.

Memory categories:
- **Episodic:** what happened during a specific run.
- **Semantic:** reusable knowledge and definitions with provenance.
- **Evidence:** source-backed observations and derived datasets.
- **Decision:** thesis, alternatives, assumptions, risk, and chosen action.
- **Outcome:** verified subsequent result, costs, and forecast error.

Memory is not truth by itself. Retrieved information must be checked for freshness and applicability.

### D. Policy, risk, and authority boundary

Keep three concepts separate:
1. **Intelligence:** what the system can infer.
2. **Capability:** what the software can technically do.
3. **Authority:** what the system is permitted to do.

Read-only collection and analysis may be automated within configured limits. Signing, trading, payments, transfers, and irreversible account operations remain locked behind explicit transaction-specific approval and independent verification.

No private keys, seed phrases, passwords, or signing secrets may enter source control, prompts, logs, or analytical memory.

## 4. Shared data contracts

All domain outputs must use a common envelope:

```json
{
  "schema_version": "1.0",
  "run_id": "stable-run-id",
  "capability": "domain.capability",
  "capability_version": "0.1.0",
  "subject": {
    "type": "asset|market|account|network|event",
    "id": "canonical-identifier",
    "network": "stellar",
    "venue": null
  },
  "observed_at": "ISO-8601",
  "retrieved_at": "ISO-8601",
  "coverage": {
    "start": null,
    "end": null,
    "completeness": "unknown"
  },
  "claims": [
    {
      "claim_id": "stable-id",
      "class": "FACT|ESTIMATE|HYPOTHESIS|FORECAST|UNKNOWN",
      "statement": "claim",
      "value": null,
      "unit": null,
      "confidence": null,
      "method": null,
      "evidence_refs": [],
      "limitations": []
    }
  ],
  "warnings": [],
  "status": "complete|partial|failed"
}
```

Contract rules:
- Never fabricate timestamps, identifiers, units, or evidence references.
- Confidence is optional; when present it must have a defined interpretation and eventually be calibrated.
- Preserve raw source references and transformation lineage.
- Mark partial results explicitly; do not silently treat missing values as zero.
- Version schemas and reject incompatible payloads rather than guessing.

### Decision record

A decision record must include:
- Decision/run ID, creation time, asset and venue identity, horizon.
- Evidence references and data-quality assessment.
- Thesis and competing hypotheses.
- Bull/base/bear or other relevant scenarios with method-supported probabilities only.
- Entry trigger, exit/target, invalidation, time stop, and no-trade alternative where relevant.
- Position/risk constraints, fees, spread, slippage, liquidity, counterparty and network risks.
- Authority state and whether any action was taken.
- Expected outcomes and later verified outcomes, kept separate.
- Model/capability versions and reproducibility metadata.

## 5. Coordination and conflict resolution

1. Orchestrator decomposes the task into evidence requirements.
2. Domain capabilities independently return claims using the shared contract.
3. Evidence service deduplicates by source identity and event identity, without deleting provenance.
4. Synthesis groups supporting, contradicting, and missing evidence.
5. Reasoning capability proposes competing explanations and tests.
6. Risk capability evaluates downside and feasibility independently of directional conviction.
7. Decision core issues a recommendation or abstains.
8. Decision and forecasts are persisted before outcomes are known.

Conflict priority:
- Primary, direct, independently corroborated evidence outranks unsupported commentary.
- Freshness is evaluated relative to the claim; newer is not automatically better.
- Correlated sources are not counted as independent confirmation.
- Unresolved material conflicts lower confidence or force abstention.
- Domain disagreement must remain visible in the decision record.

## 6. Closed-loop adaptation

Adaptation stages:
1. **Calibration:** establish baseline performance on versioned historical and held-out datasets.
2. **Inference:** record predictions and decisions before outcomes are observed.
3. **Outcome reconciliation:** append verified outcomes and actual costs.
4. **Evaluation:** measure forecast error, calibration, false positives/negatives, drawdown and net risk-adjusted results.
5. **Drift detection:** distinguish data/source drift, regime change, execution change, and model degradation.
6. **Proposal:** produce a versioned change with hypothesis, expected benefit, risks, and rollback.
7. **Validation:** compare against baseline on held-out and walk-forward data.
8. **Promotion:** deploy only if predefined acceptance criteria pass; retain rollback and audit history.

No silent online retraining or self-modification. A single profitable outcome is not evidence of improvement.

## 7. First end-to-end vertical slice

**Use case:** read-only assessment of one Stellar-native asset and a defined market pair over a specified horizon.

Pipeline:
1. Resolve exact asset identity (network, issuer, asset code) and market venue/pair.
2. Retrieve market observations from a documented source.
3. Retrieve relevant public Stellar observations from a documented source.
4. Validate timestamps, missingness, duplicate records, units, and source consistency.
5. Compute a small, explainable set of metrics: return/volatility, volume/liquidity context, spread where available, and selected on-chain activity measures.
6. Generate market, network, crowd/professional-flow hypotheses only when supporting data exists; otherwise mark unavailable.
7. Synthesize scenarios and identify contradictory evidence.
8. Apply a risk checklist and compare action with waiting/no trade.
9. Persist a decision record and an auditable event.
10. Return a human-readable report with evidence references and explicit limitations.

Initial slice deliberately excludes:
- Wallet connection or balance discovery requiring secrets.
- Transaction signing, submission, or trade execution.
- Unverified entity clustering or intent attribution.
- Social sentiment claims without a documented sample and coverage method.
- Automated strategy changes.

## 8. Evaluation and acceptance criteria

### Functional
- Every material claim has a class and evidence reference or is explicitly marked UNKNOWN.
- Missing/stale data is detected and surfaced.
- Same versioned inputs produce reproducible derived metrics.
- Contradictory evidence is retained and affects the conclusion.
- Decision records can be retrieved and traced to source observations.

### Reliability and security
- Invalid schemas and unknown fields are rejected.
- Timeouts, rate limits, malformed payloads, and partial outages fail safely.
- No credentials or signing material are accepted by the analysis pipeline.
- No external side effects occur in the first vertical slice.
- Tests cover normal, missing-data, stale-data, contradictory-data, and provider-failure episodes.

### Decision quality
- Forecasts are timestamped before outcomes.
- Baselines and held-out evaluation are defined before tuning.
- Calibration, Brier/log loss where appropriate, forecast error, false-positive rate, and abstention rate are reported.
- Strategy claims require costs, drawdown, and out-of-sample results; raw win rate is insufficient.

### Operational efficiency
- Measure latency, API calls, storage growth, compute, failure rate, and maintenance burden.
- Prefer incremental ingestion, deduplication, bounded retention, and resumable jobs.
- Do not add a component unless its measured value justifies its complexity and cost.

## 9. Normal and disrupted episode traces

### Normal
Task → scope → market/network reads → validation → domain claims → synthesis → risk review → decision → persistence → report.

Expected invariant: every conclusion is traceable to timestamped evidence and no unauthorized side effect occurs.

### Disrupted: stale market data and partial network outage
Task → provider timeout/stale response → quality gate marks data stale/partial → synthesis records missing evidence → risk gate blocks actionable recommendation → decision is ABSTAIN/WAIT → failure and source status are persisted → retry only under bounded policy.

Expected invariant: VESPER does not convert unavailable data into a confident signal and does not execute.

## 10. Implementation sequence

0. **Rust foundation:** establish the stable Rust runtime, CI checks (format, lint, tests), typed API contracts, error conventions, structured tracing, configuration validation, and a minimal Rust health/API service. Remove the obsolete Python/FastAPI runtime and its dependencies from the repository.

1. **Architecture contracts:** add typed schemas, validation tests, and versioning.
2. **Evidence and decision store:** extend persistence with provenance, decisions, forecasts, and outcomes; define migration/backup behavior.
3. **Read-only provider interfaces:** implement one market adapter and one Stellar public-data adapter with bounded requests and source metadata.
4. **Vertical-slice orchestrator:** run validation, metrics, synthesis, risk checklist, abstention, and decision persistence.
5. **Evaluation harness:** fixtures, replay, baselines, held-out tests, calibration and operational metrics.
6. **Additional intelligence domains:** add only where data and measurable evaluation exist.
7. **Controlled adaptation:** drift and change proposals, validation, promotion and rollback.
8. **Execution maturity:** simulation/paper/shadow first; live execution remains separately gated and transaction-authorized.

Each step must be independently testable and deployable. Avoid premature multi-agent complexity, a large skill catalog, or a generalized cognitive framework that has no measurable contribution.

## 11. Architecture decision record

- **ADR-001:** Build an integrated capability-and-evidence architecture, not a skill-centric system.
- **ADR-002:** Start with one read-only Stellar asset-assessment vertical slice to validate the architecture end-to-end.
- **ADR-003:** Use shared, versioned evidence and decision contracts across domain capabilities.
- **ADR-004:** Keep intelligence, technical capability, and authority separate; financial execution remains locked.
- **ADR-005:** Adaptation must be measured, versioned, validated, and reversible; no silent self-modification.
- **ADR-006:** Prefer the smallest architecture that passes the behavioral and evaluation requirements.
- **ADR-007 (APPROVED):** Rust-first. Production runtime and performance-sensitive capabilities are implemented in Rust; Python is optional for bounded research/ML tasks. Rust is the only supported production runtime; Python/FastAPI has been removed from the production codebase.

## 12. Status discipline

Use only these implementation labels:
- **VISION:** intended future behavior.
- **PLANNED:** specified, not implemented.
- **IN PROGRESS:** active implementation with incomplete acceptance criteria.
- **IMPLEMENTED:** code exists.
- **VERIFIED:** tests and evidence demonstrate the acceptance criteria.
- **OPERATIONAL:** deployed and observed working under documented conditions.

This document is the design baseline. The Rust runtime foundation is implemented and operational; the higher-level cognitive, market, Stellar, risk, and adaptive capabilities remain planned until separately implemented and verified. This architecture does not authorize financial actions.
