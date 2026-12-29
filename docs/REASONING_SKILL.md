# VESPER Reasoning Skill

**Skill:** `reasoning.assess`  
**Version:** 1.0.0  
**Status:** Implemented as a startup-registered, disabled-by-default analysis-only compiled Skill  
**Handler permission:** `core.read`  
**Authority:** No retrieval, risk-policy, signing, submission, or trade authority

## Purpose

This Skill applies deterministic checks to a structured reasoning record so VESPER can reject malformed reasoning, surface unresolved gaps, and abstain when high-stakes evidence is insufficient. It does not request or generate hidden model chain-of-thought. Callers must keep raw reasoning transcripts out of the structured free-text fields; the handler cannot reliably distinguish such text from legitimate claims or assumptions.

The runtime registers version 1.0.0 at startup in the existing Skill registry, disabled by default; enabling it remains explicit and version-specific. The current Rust runtime has no language-model provider or evidence-retrieval orchestration. The handler therefore assesses a supplied record; it does not generate a plan, hypotheses, or evidence. The supplied independent-check result and calibration metadata are assertions by the caller, not proof that a separate verifier ran or that a calibration dataset is sound.

## Procedure

1. Validate schema version, bounded collection sizes, identifiers, numeric confidence range, and unknown-field rejection.
2. Validate the subproblem dependency graph. Missing dependencies and cycles fail closed.
3. Resolve every evidence reference against the record and require source identity, URI, retrieval time, evidence tier, and freshness status.
4. Require competing hypotheses for high or critical stakes. Preserve support and contrary evidence references, assumptions, stated confidence, invalidation conditions, and independent-check metadata.
5. Inspect reported contradictions and work status. A blocked subproblem or unresolved contradiction abstains for high and critical stakes.
6. Treat stale, unknown, or explicitly unverified evidence as a high-stakes abstention condition. Do not average conflicting observations or infer that a claim is true because it has multiple references.
7. Emit one of:
   - `accepted_for_review`: structural checks passed; this is not approval to act.
   - `requires_review`: record is incomplete or uncertain but no hard abstention condition fired.
   - `abstain`: the record cannot support a high-stakes conclusion under the stated checks.
8. Return the structured input record and deterministic findings. No free-form model rationale is added.

## Input contract

The handler accepts a JSON object up to the Skill runtime's normal 64 KiB input cap. All fields are required unless their type is explicitly optional. Unknown fields are rejected, including a purported hidden chain-of-thought field.

```json
{
  "schema_version": "1.0.0",
  "task_id": "asset-review-001",
  "question": "Which explanation best fits the observed evidence?",
  "risk_level": "high",
  "subproblems": [
    {"id":"facts","description":"Verify primary facts","depends_on":[],"status":"verified"},
    {"id":"alternatives","description":"Compare explanations","depends_on":["facts"],"status":"verified"}
  ],
  "evidence": [
    {
      "id":"ev-1","claim":"The primary record reports the observation.",
      "source_id":"source-1","source_uri":"https://example.org/record",
      "retrieved_at_ms":1780000000000,"event_at_ms":1779999000000,
      "tier":"primary","status":"current"
    }
  ],
  "hypotheses": [
    {
      "id":"h1","statement":"Explanation one fits the evidence.",
      "supporting_evidence_ids":["ev-1"],"contrary_evidence_ids":[],
      "assumptions":["The source is complete."],
      "invalidation_conditions":["A newer primary record contradicts the claim."],
      "confidence":0.6,
      "independent_check":{
        "method":"Factored source check",
        "result":"supported",
        "evidence_ids":["ev-1"]
      }
    },
    {
      "id":"h2","statement":"Explanation two remains possible.",
      "supporting_evidence_ids":[],"contrary_evidence_ids":["ev-1"],
      "assumptions":["The source omits a relevant event."],
      "invalidation_conditions":["Independent records confirm complete coverage."],
      "confidence":0.4,
      "independent_check":{
        "method":"Independent retrieval",
        "result":"inconclusive",
        "evidence_ids":["ev-1"]
      }
    }
  ],
  "contradictions": [],
  "proposed_conclusion": "Explanation one is plausible, subject to review.",
  "selected_hypothesis_id": "h1",
  "calibration": {
    "status":"uncalibrated","scope":null,
    "resolved_sample_count":null,"brier_score":null,"evidence_ids":[]
  },
  "failure_modes": ["The source may omit a relevant event."]
}
```

Calibration status may be `out_of_sample_validated` only with a nonempty stated scope, positive resolved sample count, a Brier score in [0,1], and at least one evidence reference. These values remain caller-attested. No arbitrary minimum sample cutoff is imposed: sample adequacy depends on uncertainty, scope, label quality, dependence, and regime coverage.

## Output and safe interpretation

The response includes the schema version, task ID, review status, explicit `analysis_only` authority, calibration attestation, original structured record, and findings. Skill execution is persisted by the existing idempotent runtime. The handler does not persist separate records, ingest hidden CoT, create a forecast, compute financial quantities, call a verifier, or change policy.

`accepted_for_review` means only that the supplied record passed these deterministic checks. It is not independent confirmation, factual correctness, a trade recommendation, or authorization. The current implementation does not parse natural-language invalidation predicates or independently determine materiality; callers must state structured evidence and contradictions accurately.

## Research basis and limits

The research package provides strong reasons to separate verifiable artifacts from free-form self-critique and to check intermediate work rather than judge only the final answer. Chain-of-Verification studies independent fact-check questions on factual QA and long-form generation; it does not establish accuracy for financial arithmetic, economic causality, or stale market data. [CoVe, Findings of ACL 2024](https://aclanthology.org/2024.findings-acl.212/)

ProcessBench evaluates earliest error detection on 3,400 competition and Olympiad math solutions with human labels. It supports process-level evaluation as a design pattern, while transfer to noisy financial decisions remains unproven. [ProcessBench, ACL 2025](https://aclanthology.org/2025.acl-long.50/)

The supplied corrections explicitly downgrade unreplicated mechanisms and reject fixed calibration-sample and ADR-count cutoffs. They also warn that conformal guarantees require exchangeability, which market regime changes can violate. This v1 therefore reports caller calibration metadata and uses conservative evidence-status abstention; it does not claim conformal or probabilistic risk guarantees. Homogeneous role-play debate, hidden-CoT auditing, ungrounded self-correction, learned PRMs, and live search/rollout remain outside this Skill.

## Acceptance criteria

The committed unit suite covers:
- A complete high-stakes record returns `accepted_for_review` and `analysis_only`.
- One-hypothesis high-stakes records, missing decomposition, unresolved contradictions, stale or unverified referenced evidence, missing independent checks, and an inconclusive check on the selected hypothesis abstain.
- Cyclic task graphs and unknown evidence references are rejected.
- Incomplete low-stakes records route to review.
- Unknown fields, including a separate hidden-CoT field, are rejected. Raw reasoning text inside otherwise valid free-text fields is outside the handler's ability to detect.

This test suite establishes contract behavior, not improved reasoning accuracy. Broader evaluation must use blinded, labeled VESPER traces and measure first-error recall, false-abstention and false-acceptance rates, evidence-grounding rate, calibration with uncertainty intervals, cost/latency, and process quality separately from realized outcomes. Do not activate live trading as part of this Skill.
