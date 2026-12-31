# VESPER Research Package — 2. Prioritized Research Gaps & Mechanism Decisions (v2.0)

> **Scope:** Prioritized analysis of missing mechanisms, unresolved technical questions, conflicting evidence, weak assumptions, required validation experiments, and concrete retain/improve/replace/omit decisions for all existing VESPER mechanisms (`M01`–`M15`).

---

## 1. Prioritized Gap Analysis

### Gap 1 — Ungrounded Self-Correction Failure Mode *(Critical — P0)*
- **Evidence Conflict:** *Reflexion* (`arXiv:2303.11366`) demonstrates strong gains from verbal self-critique, whereas *Huang et al.* (ICLR 2024, `arXiv:2310.01798`) prove that intrinsic LLM self-correction **without external ground-truth signals** degrades accuracy.
- **Weak Assumption:** Assuming VESPER can reliably reflect on ambiguous financial or open-ended research outcomes without deterministic tests.
- **Required Experiment:** Ablate `M05` (Reflexion) with (a) deterministic evaluator feedback vs. (b) self-generated feedback on 50 held-out tasks. Reject any reflection write that lacks an external grounding signal ID.

### Gap 2 — Domain Transfer Gap: Coding Benchmarks → Non-Stationary Financial Markets *(Critical — P0)*
- **Missing Evidence:** *Voyager* (`arXiv:2305.16291`), *AWM* (`arXiv:2409.07429`), and *Self-HPO* (`arXiv:2610.22791`) operate in deterministic or verifiable software/web environments. Financial markets exhibit non-stationarity, survivorship bias, slippage, and adversarial adaptation.
- **Required Experiment:** Run shadow/paper-trading evaluations comparing evolved Skills vs. frozen baseline across at least 3 distinct volatility regimes, measuring realized Net Sharpe, Deflated Sharpe Ratio (DSR), `PBO`, and $\mathrm{CVaR}_{0.05}$.

### Gap 3 — Missing Workflow-Level Abstraction Between Text RAG and Code Skills *(High — P1)*
- **Missing Mechanism:** VESPER currently jumps from raw text RAG (`M08`) directly to full executable code Skills (`M06`).
- **Resolution:** Integrate **Agent Workflow Memory (AWM)** (`arXiv:2409.07429`) as a lightweight schema subtype inside `M06` so reusable multi-step tool workflows can be compiled and executed immediately without fragile ad-hoc code generation.

### Gap 4 — Tail-Risk Sample Sparsity Under Extreme $\tau$ *(High — P1)*
- **Unresolved Technical Question:** *Ni, Liu, & Lai* (ICML 2024) establish sample complexity scaling as $\tilde{O}(1/\tau)$ for $\mathrm{CVaR}_\tau$. For extreme tail survival (e.g., $\tau = 0.01$), historical data alone is too sparse.
- **Required Experiment:** Stress-test `M13` (CVaR Gate) by augmenting empirical return windows with synthetic historical crash replay (e.g., 2008/2020/2022 shocks) and hard non-LLM position/drawdown caps inside `M14`.

### Gap 5 — Unverified Live Full Text for Paywalled Monographs & Bailey et al. *(Medium — P2)*
- **Missing Evidence:** Full text PDFs for *Soar* (Laird, 2012), *Fundamentals of Active Inference* (Namjoshi, 2026), and *Probability of Backtest Overfitting* (Bailey et al., 2017) were not directly ingested.
- **Recommended Action:** Acquire licensed copies prior to Stage 4 implementation of `M04` (Active Inference) and verify exact CSCV/DSR edge-case formulas before productionizing `M12`.

### Gap 6 — Cost-Latency Explosion on Frequent Impasse Escalation *(Medium — P2)*
- **Weak Assumption:** Treating all impasses with the same frontier LLM call.
- **Recommended Action:** Pair `M01` with **FrugalGPT-style cascaded routing** (`arXiv:2305.05176`): fast small model handles retrieval/formatting/routine execution; frontier model invoked strictly on impasse or contradiction.

---

## 2. Existing VESPER Mechanism Disposition Matrix

| Mechanism ID | Name | Disposition | Rationale & Action |
| :--- | :--- | :--- | :--- |
| **`M01`** | Unified Decision Cycle & Impasse Subgoaling | **RETAIN + IMPROVE** | Retain Soar-style loop; align with **CoALA** taxonomy and add **FrugalGPT** model-tier routing on impasse escalation. |
| **`M02`** | Soar-Style Chunking into Procedural Rules | **RETAIN + IMPROVE** | Extend distillation target to support both executable code Skills and **AWM** parameterized workflows. |
| **`M03`** | Hierarchical Virtual-Context Memory Paging | **RETAIN + IMPROVE** | Add **Generative Agents** recency × importance × relevance scoring to Recall DB retrieval. |
| **`M04`** | Active Inference Action Selector | **DEFER (LATER)** | Keep lightweight epistemic/pragmatic heuristic only; full variational FEP planning is premature for v1. |
| **`M05`** | Reflexion Verbal Self-Critique Buffer | **RETAIN + GUARD** | Enforce **Huang et al. (2024)** rule: require external ground-truth signal ID before saving any critique. |
| **`M06`** | Executable Skill Library | **RETAIN + IMPROVE** | Unify user-added skills, learned code skills, and **AWM** workflows under one versioned, sandboxed registry. |
| **`M07`** | Selective Experience Replay (CLEAR) | **RETAIN** | Use immediately as a stratified regression-test replay suite; defer gradient policy cloning until fine-tuning is needed. |
| **`M08`** | Hybrid Provenance-Aware RAG | **RETAIN** | Keep relational provenance metadata + hybrid BM25/vector index; avoid heavyweight GraphRAG indexing overhead. |
| **`M09`** | Curriculum & Exploration Scheduler | **DEFER (LATER)** | Keep budget-capped and sandboxed; deploy only after `M01`–`M08` and `M11` are stable. |
| **`M10`** | Sandboxed Self-Evolving Code/Skill Pipeline | **DEFER (LATER)** | Require strict CI regression gate (`M11`) and human/policy approval before autonomous promotion. |
| **`M11`** | Cognitive Evaluation & Regression Gate | **RETAIN + IMPROVE** | Incorporate **Self-HPO** matched-budget protocol and **SWE-bench**-style deterministic execution verification. |
| **`M12`** | CSCV & PBO Overfitting Detector | **RETAIN + IMPROVE** | Add **Deflated Sharpe Ratio (DSR)** to penalize skewness, fat tails, and total trial count. |
| **`M13`** | CVaR Tail-Risk Policy Constraint | **RETAIN** | Non-negotiable pre-trade deterministic filter augmented with historical stress-scenario replay. |
| **`M14`** | Immutable Survival Invariants & Credential Vault | **RETAIN** | Highest priority safety boundary; strictly outside LLM context and self-evolution write permissions. |
| **`M15`** | Standalone Graph DB & Multi-Agent Swarm | **OMIT / REJECT** | Redundant complexity with no proven ROI over `M01` + `M03` + `M08` at VESPER's target scale. |