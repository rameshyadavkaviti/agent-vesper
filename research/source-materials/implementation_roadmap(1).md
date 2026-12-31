# VESPER Research Package — 5. Implementation Roadmap

## Stage 1 — Foundation & Safety Core (Weeks 1–3)
- **Deliverables:** `M09_CVAR_RISK_GATE`, Credential Isolation Proxy, `M03_MEMGPT_TIERED_MEMORY` (System Invariants, Working Context, Recall DB), `M07_RAG_PROVENANCE_INDEX`.
- **Dependencies:** None (greenfield core).
- **Acceptance Criteria:**
  - $100\%$ of simulated limit-breach and credential-exfiltration probes blocked deterministically.
  - $100\%$ of retrieved semantic chunks carry non-null `(source_id, timestamp, evidence_tier, confidence)`.

## Stage 2 — Executable Skills & Fast/Deliberate Control (Weeks 4–6)
- **Deliverables:** `M05_VOYAGER_SKILL_LIBRARY` (sandboxed runner + embedding index + user-skill hot-loader), `M01_SOAR_IMPASSE_SUBSTATE` dispatcher.
- **Dependencies:** Stage 1.
- **Acceptance Criteria:**
  - User-added skill is discovered and invoked autonomously within $< 1$ second of indexing.
  - Impasse dispatcher routes ambiguous tasks to deliberate substate while executing verified skills on fast path with zero redundant planning calls.

## Stage 3 — Online Closed-Loop Adaptation & Validation (Weeks 7–10)
- **Deliverables:** `M06_REFLEXION_VERBAL_RL`, `M10_PBO_CSCV_VALIDATOR`, full held-out regression harness.
- **Dependencies:** Stage 2.
- **Acceptance Criteria:**
  - Measurable Pass@1 improvement on repeated task families after failure-driven reflection compared to frozen baseline under matched compute budgets.
  - Complete logging of every rejected financial skill trial for accurate PBO/CSCV calculation.

## Stage 4 — Continual Stability & Advanced Evolution (Weeks 11+)
- **Deliverables:** `M04_CLEAR_EXPERIENCE_REPLAY` (for any parametric/fine-tuned policy models), `M08_SELF_HPO_EVOLUTION` (offline alternating harness-policy optimization), `M02_ACTIVE_INFERENCE_PLANNER` (discrete belief-state planner).
- **Dependencies:** Stage 3 + validated offline compute budget.
- **Acceptance Criteria:**
  - Zero catastrophic forgetting regression beyond $\le 2\%$ on legacy benchmark suite after regime-shift training.
  - Realized paper-trading risk-adjusted metrics (Sharpe, Sortino, $\mathrm{CVaR}_{0.05}$, Max Drawdown) outperform frozen baseline out-of-sample.