# VESPER Implementation Roadmap & Verification Plan

## Phase 1: Core Kernel & Working Memory (Weeks 1–3)
*   Implement the typed `GlobalWorkspace`, `Goal`, and `Percept` schemas with strict token-budget enforcement.
*   Build the synchronous single-cycle orchestrator (Perceive → Attend → Retrieve → Act → Verify).
*   Instrument structured OpenTelemetry traces for every cognitive cycle.

## Phase 2: Hybrid Memory Stack (Weeks 4–7)
*   Deploy append-only Episodic Store (relational metadata + vector index).
*   Deploy Semantic Property Graph with temporal validity (`valid_from`, `valid_until`) and provenance links.
*   Implement hybrid ACT-R activation + cosine similarity retrieval with automated recency/salience benchmarks.

## Phase 3: Procedural Skill Engine & Dual-Speed Control (Weeks 8–10)
*   Build the versioned Skill Registry with JSON Schema validation, preconditions, and postcondition verifiers.
*   Implement Bayesian reliability tracking and System 1 / System 2 gated routing.
*   Add sandboxed execution with deterministic timeout and rollback hooks.

## Phase 4: Motivation, Metacognition & Consolidation (Weeks 11–14)
*   Implement the Homeostatic Drive vector and Goal Arbitration hysteresis.
*   Build the Metacognitive Supervisor (stall detection, ECE calibration tracking, budget guardrails).
*   Deploy the asynchronous Offline Consolidation worker (episodic replay → semantic triple extraction → skill compilation).

## Phase 5: Hardening & Continuous Evaluation (Ongoing)
*   Establish regression suites covering long-horizon planning, stale-fact rejection, loop recovery, and skill drift quarantine.
*   Track production KPIs: System 1 hit rate, token cost per goal, recovery latency, and memory retrieval precision.