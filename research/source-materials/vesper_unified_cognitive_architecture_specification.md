# VESPER: Unified Implementation-Oriented Cognitive Architecture

## 1. Architectural Vision & Design Principles

**VESPER** is a hybrid neuro-symbolic, Global-Workspace-driven cognitive architecture designed for long-lived autonomous AI agents. It combines the expressive reasoning of foundation models with explicit memory governance, homeostatic motivation, metacognitive supervision, and verifiable skill execution.

### Core Design Principles
1.  **Bounded Global Workspace:** Working memory is strictly capacity-budgeted and curated via attention competition rather than unbounded context concatenation.
2.  **Typed Structured State:** All cognitive artifacts (percepts, goals, episodes, facts, skills) conform to explicit schemas with provenance, timestamps, and confidence scores.
3.  **Dual-Speed Execution:** Fast-path **System 1** routing handles routine situations; **System 2** deliberation activates dynamically on uncertainty, conflict, novelty, or high stakes.
4.  **Closed-Loop Verification:** Actions carry explicit preconditions, expected effects, and postcondition verifiers. Prediction errors feed both immediate recovery and long-term learning.
5.  **Lifecycle Separation:** Online execution stays low-latency; expensive abstraction, skill compilation, and pruning run asynchronously in an offline consolidation loop.

---

## 2. System Topology & Component Interactions

```
                     ┌──────────────────────────────────────┐
                     │       METACOGNITIVE SUPERVISOR       │
                     │  (Confidence, Conflict, Cost, Drift) │
                     └──────────────────┬───────────────────┘
                                        │ monitor / control
┌─────────────┐     ┌───────────────────▼───────────────────┐     ┌──────────────┐
│ PERCEPTION  │────►│           GLOBAL WORKSPACE            │◄───►│   DRIVE &    │
│  & SENSORY  │     │  (Attention Gate, Active Goal Frame,  │     │  MOTIVATION  │
│   ROUTER    │     │   Working Beliefs, Scratchpad)        │     │   ENGINE     │
└─────────────┘     └─────────┬───────────┬───────────┬─────┘     └──────────────┘
                              │           │           │
           ┌──────────────────┘           │           └──────────────────┐
           ▼                              ▼                              ▼
┌─────────────────────┐        ┌─────────────────────┐        ┌─────────────────────┐
│   EPISODIC MEMORY   │        │   SEMANTIC MEMORY   │        │  PROCEDURAL MEMORY  │
│ (Temporal + Vector  │        │ (Knowledge Graph +  │        │  (Skill Registry +  │
│   Event Journal)    │        │  Causal Schemas)    │        │   Success Priors)   │
└──────────┬──────────┘        └──────────▲──────────┘        └──────────┬──────────┘
           │                              │                              │
           └────────────► OFFLINE CONSOLIDATION ENGINE ◄─────────────────┘
                                          │
                                          ▼
                              ┌─────────────────────┐
                              │  SKILL SELECTION &  │
                              │  EXECUTION RUNTIME  │
                              └─────────────────────┘
```

### The VESPER Cognitive Cycle
1.  **Perceive:** Ingest external events, tool outputs, and internal telemetry; extract typed `Percept` objects and compute novelty/surprise relative to active expectations.
2.  **Appraise & Attend:** Update the `DriveState`; run attention competition across new percepts, active goals, and memory cues to admit top-$K$ items into the **Global Workspace**.
3.  **Retrieve:** Broadcast the workspace frame to Episodic, Semantic, and Procedural memories; fuse retrieved candidates using hybrid activation scoring.
4.  **Deliberate (Mode-Gated):**
    *   *Fast Path (System 1):* If top skill confidence $\ge \theta_{\text{fast}}$ and risk is low, select immediately.
    *   *Slow Path (System 2):* If ambiguity, impasse, or high stakes exist, invoke multi-step planning, counterfactual simulation, and constraint checking.
5.  **Execute & Verify:** Run the selected skill inside a sandboxed runtime; compare observed postconditions against expected effects; compute `prediction_error`.
6.  **Record & Adapt:** Append an `Episode` to Episodic Memory; update skill reliability priors and goal state; emit alerts to the Metacognitive Supervisor.

---

## 3. Core Data Models (JSON/TypeScript-Equivalent Schemas)

### 3.1 Working Memory Frame (`GlobalWorkspace`)
```json
{
  "cycle_id": "uuid",
  "timestamp": "iso8601",
  "active_goal_id": "uuid",
  "mode": "SYSTEM_1 | SYSTEM_2 | REFLECTION | SAFE_HOLD",
  "token_budget": { "used": 2400, "limit": 8192 },
  "salient_percepts": ["PerceptRef[]"],
  "active_beliefs": ["BeliefClaim[]"],
  "candidate_skills": ["SkillCandidate[]"],
  "expected_outcome": { "description": "string", "confidence": 0.0 },
  "metacognitive_state": { "uncertainty": 0.0, "conflict": 0.0, "stall_count": 0 }
}
```

### 3.2 Episodic Memory Record (`Episode`)
```json
{
  "episode_id": "uuid",
  "timestamp": "iso8601",
  "goal_id": "uuid",
  "context_summary": "string",
  "embedding": "float32[1536]",
  "state_before": "StateSnapshot",
  "action_taken": { "skill_id": "string", "params": {} },
  "state_after": "StateSnapshot",
  "outcome": "SUCCESS | PARTIAL | FAILURE | ABORTED",
  "valence": -0.4,
  "surprise": 0.82,
  "causal_parent_ids": ["uuid[]"],
  "consolidated": false
}
```

### 3.3 Semantic Knowledge Unit (`SemanticTriple`)
```json
{
  "triple_id": "uuid",
  "subject": "EntityID",
  "predicate": "RelationType",
  "object": "EntityID | Literal",
  "confidence": 0.91,
  "support_episode_ids": ["uuid[]"],
  "valid_from": "iso8601",
  "valid_until": null,
  "embedding": "float32[1536]"
}
```

### 3.4 Procedural Skill (`Skill`)
```json
{
  "skill_id": "string",
  "version": "semver",
  "description": "string",
  "preconditions": ["Predicate[]"],
  "parameters_schema": "JSONSchema",
  "expected_effects": ["Predicate[]"],
  "implementation_ref": "tool:// | workflow://",
  "stats": {
    "invocations": 142,
    "success_rate": 0.93,
    "avg_latency_ms": 640,
    "avg_cost_tokens": 310
  }
}
```

### 3.5 Goal Node (`Goal`)
```json
{
  "goal_id": "uuid",
  "parent_goal_id": "uuid | null",
  "title": "string",
  "status": "PROPOSED | ACTIVE | SUSPENDED | BLOCKED | SUCCEEDED | FAILED",
  "priority": 0.85,
  "urgency": 0.70,
  "drive_alignment": { "task_completion": 0.9, "epistemic_gain": 0.3 },
  "success_criteria": ["Predicate[]"],
  "retry_budget": 3
}
```

---

## 4. Key Algorithms

### 4.1 Hybrid Memory Activation & Retrieval
Combines ACT-R base-level activation with semantic similarity and emotional/surprise salience:
```python
def score_episode(ep, query_emb, now, weights=(0.30, 0.35, 0.20, 0.15)):
    w_rec, w_sim, w_sal, w_imp = weights
    dt_hours = max((now - ep.timestamp).total_seconds() / 3600.0, 0.01)
    base_recency = 1.0 / (dt_hours ** 0.5)              # Power-law decay
    similarity = cosine_similarity(ep.embedding, query_emb)
    salience = min(1.0, abs(ep.valence) + ep.surprise) / 2.0
    importance = ep.goal_priority_at_time
    return w_rec * base_recency + w_sim * similarity + w_sal * salience + w_imp * importance
```

### 4.2 Context-Aware Skill Selection
```python
def select_skill(workspace, candidate_skills, ctx_emb):
    feasible = [s for s in candidate_skills if check_preconditions(s, workspace.active_beliefs)]
    if not feasible:
        return trigger_impasse_subgoal("NO_FEASIBLE_SKILL", workspace)

    scored = []
    for s in feasible:
        sim = cosine_similarity(s.embedding, ctx_emb)
        rel = beta_mean(s.stats.successes, s.stats.failures)  # Thompson/Bayesian prior
        cost_penalty = normalize_cost(s.stats.avg_latency_ms, s.stats.avg_cost_tokens)
        score = 0.40 * sim + 0.40 * rel - 0.20 * cost_penalty
        scored.append((score, s))

    best_score, best_skill = max(scored, key=lambda x: x[0])
    if best_score < SYSTEM1_THRESHOLD or workspace.metacognitive_state.conflict > CONFLICT_THRESHOLD:
        return escalate_to_system2(workspace, scored[:5])
    return best_skill
```

### 4.3 Metacognitive Mode Controller
*   **Stall Detection:** If the last $N=3$ cycles exhibit embedding similarity $> 0.92$ on `state_after` without goal progress → trigger `STRATEGY_PIVOT` or `SUBGOAL_DECOMPOSITION`.
*   **Epistemic Escalation:** If uncertainty $> 0.65$ → prefer information-gathering skills (high VoI) before mutating external state.
*   **Budget Guardrail:** If token/time burn exceeds 80% of goal allocation without partial milestone completion → suspend and escalate to human/orchestrator.

---

## 5. Memory Lifecycle & Consolidation Pipeline

| Stage | Trigger | Operations | Output |
| :--- | :--- | :--- | :--- |
| **Encoding** | End of every cognitive cycle | Write `Episode`, compute embedding, compute surprise & valence | Immutable log entry |
| **Indexing** | Streaming (< 50ms) | Insert into vector index + temporal graph + goal-id secondary index | Retrievable episode |
| **Consolidation** | Idle window or every $K$ episodes | Cluster high-surprise/repeated episodes; extract causal triples; resolve contradictions via temporal validity | Updated `SemanticTriple` graph |
| **Skill Compilation** | Successful multi-step trace repeated $\ge 2$ times | Parameterize trace, synthesize preconditions/postconditions, run sandbox regression test | Versioned `Skill` |
| **Forgetting / Compaction** | Storage threshold or low activation | Merge redundant low-salience episodes into period summaries; archive cold blobs | Bounded index footprint |

---

## 6. Evaluation Framework & Metrics

1.  **Task Performance:** End-to-end completion rate, partial milestone score, and long-horizon plan adherence across multi-hour/multi-day benchmarks.
2.  **Memory Quality:** Retrieval Precision@K / Recall@K, temporal accuracy (avoiding stale facts), and episodic-to-semantic generalization fidelity.
3.  **Adaptation & Learning:** Sample efficiency (steps to recover from novel failure), skill reuse ratio, and post-consolidation latency reduction.
4.  **Metacognitive Calibration:** Expected Calibration Error (ECE) between predicted confidence and actual success rate; stall-recovery rate.
5.  **Operational Efficiency:** Tokens per resolved goal, P95 cognitive cycle latency, and System 1 / System 2 invocation ratio.

---

## 7. Failure Modes & Mitigations

| Failure Mode | Root Cause | Architectural Mitigation |
| :--- | :--- | :--- |
| **Context Poisoning / Hallucinated Memory** | Unverified LLM beliefs promoted to semantic store | Enforce `support_episode_ids` provenance + confidence gating + temporal validity intervals |
| **Goal Thrashing** | Rapid oscillation between competing drives/goals | Hysteresis bonus for active `INTENTION` + minimum commitment window |
| **Infinite Reflection Loop** | Metacognitive monitor repeatedly triggers System 2 | Hard `stall_count` ceiling + deterministic fallback to safe-hold / escalation |
| **Catastrophic Forgetting / Bloat** | Aggressive pruning or unbounded append-only logs | Tiered storage (hot/warm/cold) + summary compression preserving causal hubs |
| **Skill Drift** | External API/environment changes break compiled skills | Rolling Bayesian reliability tracking; automatic quarantine when `success_rate < threshold` |

---

## 8. Engineering Trade-Offs

*   **Latency vs. Thoroughness:** Always-on System 2 deliberation improves accuracy on hard problems but inflates cost 5–15×. VESPER uses gated System 1/2 switching calibrated by confidence and risk.
*   **Structured Graph vs. Pure Vector RAG:** Pure vectors are flexible and cheap to index but fail at multi-hop causal/temporal queries. Hybrid graph + vector adds schema maintenance overhead while guaranteeing auditable provenance.
*   **Autonomy vs. Controllability:** Self-modifying procedural skills accelerate capability growth but introduce regression risk. Mandatory sandboxed validation and versioned rollback decouple innovation from production stability.