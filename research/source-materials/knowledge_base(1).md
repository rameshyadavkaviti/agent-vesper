# VESPER Research Package — 2. Knowledge Base

This knowledge base classifies all verified source concepts, inferred syntheses, and engineering mappings across the six required domains (A–F).

---

## A. Cognitive Architecture
- **Problem-Space Computational Model (PSCM) & Impasses/Substates** (*Verified: Soar, Laird 2012*)
  - **Concept:** Cognition proceeds by proposing and selecting operators in a problem space. When knowledge is insufficient or operators tie/conflict, an **impasse** triggers automatic creation of a **substate** for deliberate reasoning, lookahead, or planning.
  - **VESPER Mapping:** Fast-path execution uses cached Skills/rules; uncertainty or execution failure triggers a deliberate reasoning substate (LLM + verification).
- **Perception–Action Loop via Active Inference** (*Verified: Namjoshi 2026 metadata / FEP standard*)
  - **Concept:** Agents maintain a generative model of hidden environment states and minimize variational free energy (perception/belief updating) and expected free energy (action selection balancing epistemic exploration and pragmatic goal-seeking).
  - **VESPER Mapping:** Unifies market-state estimation, uncertainty tracking, and capital-preserving action selection.
- **Asset State Formalism** (*Verified: Zhou et al. 2026, arXiv:2608.03392v4*)
  - **Concept:** An agent's non-parametric state is formally represented as:
    $$\mathcal{S}_t = (\mathcal{M}_t, \mathcal{K}_t, \mathcal{T}_t, \mathcal{C}_t)$$
    where $\mathcal{M}_t$ = memory, $\mathcal{K}_t$ = skills, $\mathcal{T}_t$ = tools, and $\mathcal{C}_t$ = context.
  - **Operational Boundary:** Repairing an output $z_t$ is *task solving*. True **self-evolution** requires updating an identifiable component of $\mathcal{A}_t$ (or $\mathcal{S}_t$), retaining it, reusing it on subsequent tasks, and demonstrating measurable capability gain.

## B. Memory Systems
- **Multi-Tiered OS Memory Hierarchy** (*Verified: MemGPT, Packer et al. 2023/2024*)
  - **Main Context (RAM):** System instructions (read-only invariants), Working Context (read/write scratchpad), FIFO Message Queue.
  - **External Context (Disk):** Recall Storage (searchable chronological/episodic log) and Archival Storage (vector-indexed semantic/long-term store).
  - **Control Flow:** Self-directed memory read/write/page function calls using a `request_heartbeat` flag to chain operations vs. yielding to external events.
- **Four-Memory Functional Split** (*Synthesized: Soar + MemGPT + Voyager + Reflexion*)
  - **Working Memory:** Current prompt/context + active market/task state.
  - **Episodic Memory:** Timestamped execution traces, trades, tool invocations, and Reflexion failure critiques.
  - **Semantic Memory:** Non-parametric RAG document/knowledge index with provenance tags.
  - **Procedural Memory:** Executable, versioned Skill library (Voyager-style code modules + user-added skills).
- **Catastrophic Forgetting Mitigation via CLEAR** (*Verified: Rolnick et al. 2019, arXiv:1811.11682v2*)
  - **Mechanism:** Off-policy experience replay (50/50 novel/replay ratio) combined with reservoir sampling (unrolls stored/dropped atomically) and behavioral cloning losses:
    $$\mathcal{L}_{\text{policy-cloning}} = D_{\mathrm{KL}}\!\left(\pi_{\text{hist}} \parallel \pi_{\theta}\right), \quad \mathcal{L}_{\text{value-cloning}} = \left\|V_{\text{hist}} - V_{\theta}\right\|_2^2$$
  - **Key Advantage:** Requires **no task boundaries**, making it directly applicable to non-stationary financial regimes.

## C. Learning and Adaptation
- **Verbal Reinforcement Learning** (*Verified: Reflexion, Shinn et al. 2023*)
  - **Mechanism:** Converts scalar or binary environment feedback into structured linguistic self-reflections stored in long-term episodic memory, conditioning future attempts without updating neural weights.
- **Open-Ended Skill Acquisition & Automatic Curriculum** (*Verified: Voyager, Wang et al. 2023*)
  - **Mechanism:** Bottom-up curriculum proposes next tasks just beyond current capability; generated code Skills are executed, debugged using execution errors, checked by a **self-verification module**, and indexed by embedding for compositional reuse.
  - **Verified Ablation Impact:** Removing the automatic curriculum reduces discovered items by **93%**; removing self-verification reduces them by **73%**.
- **Harness-Policy Co-Evolution** (*Verified: Self-HPO, Wei et al. 2026, arXiv:2610.22791*)
  - **Mechanism:** Alternates **H-step** (agent analyzes failures and proposes harness/prompt/tool-wrapper updates) and **P-step** (policy optimization under the selected harness). Hard tasks feed back into the next H-step. Yields superadditive gains over harness-only or policy-only updates.

## D. Knowledge Engineering
- **Parametric + Non-Parametric Hybrid Memory** (*Verified: RAG, Lewis et al. 2020*)
  - **Mechanism:** Raw-text external index provides human-readable interpretability, provenance verification, and dynamic hot-updating (add/edit/revoke facts without retraining).
- **Executable Capability Compilation** (*Synthesized: Voyager + Zhou et al. 2026*)
  - Knowledge must not remain inert text. Declarative insights are transformed into versioned, schema-validated **Skills** ($\mathcal{K}_t$) or **Tools** ($\mathcal{T}_t$) with unit tests, input/output contracts, and permission boundaries (preserving credential isolation).
- **Contradiction & Provenance Handling** (*Engineering Recommendation*)
  - Every knowledge entry carries `(source_id, timestamp, evidence_tier, confidence, supersedes_id)`. Contradictory claims trigger an impasse substate requiring empirical verification before promotion to semantic/procedural memory.

## E. Evaluation
- **Strict Self-Evolution Attribution Protocol** (*Verified: Zhou et al. 2026, arXiv:2608.03392v4*)
  - Every retained agent update must be evaluated against the frozen pre-update baseline under **matched compute/attempt budgets**, on **held-out tasks**, and tracked **longitudinally** for regressions and cost increases.
- **Preventing False Improvements** (*Synthesized: Zhou et al. 2026 + Bailey et al. 2017*)
  - Distinguish *single-task recovery* (extra retries) from *generalized capability gain*. Track Pass@1 (reliability) separately from Pass@k (capability frontier), as demonstrated in Self-HPO.

## F. Financial Intelligence & Risk Sensitivity
- **Conditional Value-at-Risk (CVaR) Objective** (*Verified: Ni, Liu, & Lai, ICML 2024*)
  - **Definition:** For random outcome $X$ and tail risk tolerance $\tau \in (0, 1]$, CVaR is a coherent risk measure (monotonic, positively homogeneous, sub-additive, translation-invariant) capturing the expected outcome in the worst $\tau$-fraction of scenarios:
    $$\mathrm{CVaR}_{\tau}(X) := \sup_{b \in \mathbb{R}} \left\{ b - \frac{1}{\tau}\,\mathbb{E}\!\left[(b - X)_+\right] \right\}$$
  - **Reward-Free Exploration (`CVaR-RF-UCRL`):** Explores environment dynamics without committing to a single reward function, enabling later safe planning for arbitrary survival/return objectives. Sample complexity grows as $\tilde{O}(1/\tau)$ for smaller tail tolerance $\tau$.
- **Avoiding Backtest Overfitting** (*Standard Finance Theory: Bailey et al. 2017*)
  - Estimate the Probability of Backtest Overfitting (PBO) using Combinatorially Symmetric Cross-Validation (CSCV) across strategy trials. Reject any self-evolved trading policy whose candidate search induces unacceptable PBO or violates capital-survival drawdown invariants.