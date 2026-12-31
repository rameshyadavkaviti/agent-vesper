# VESPER Research Package — 1. Expanded Source Catalog (v2.0)

> **Epistemic Hygiene & Compatibility Notice:** This catalog expands and strengthens the original 10-target VESPER `SOURCE_CATALOG.md` and integrates the four VEYRIX cognitive capability pillars. Every entry is categorized across the 9 research domains, deduplicated, ranked by priority (`essential`, `useful`, `later`, `reject`), and marked with verified bibliographic metadata, access status, evidence quality, and explicit mappings to VESPER mechanisms (`M01`–`M15`). Paywalled monographs are referenced strictly via publisher metadata and open-access scholarly citations without bypassing access controls.

---

## Domain 1: Integrated Cognition, Soar-like Architectures, Executive Control & Active Inference

### 1.1 The Soar Cognitive Architecture *(Baseline Retained — Essential)*
- **Citation:** John E. Laird. *The Soar Cognitive Architecture*. The MIT Press, 2012. ISBN `9780262301145` | DOI: `10.7551/mitpress/7688.001.0001`.
- **Direct Link:** [MIT Press Direct](https://direct.mit.edu/books/monograph/2938/The-Soar-Cognitive-Architecture)
- **Access Status:** `RESTRICTED / PAYWALLED` (Metadata, ToC, chapter DOIs verified).
- **Evidence Quality:** High (Foundational Architectural Theory).
- **Core Mechanism & Findings:** Problem-Space Computational Model (PSCM) with unified decision cycle, impasse-driven subgoaling, and chunking into production rules.
- **VESPER Mapping:** `M01` (Unified Decision Cycle & Impasse Subgoaling), `M02` (Chunking).
- **I/O, State & Cost:** Low orchestration overhead; LLM calls invoked only on impasse.
- **Priority:** `essential`

### 1.2 Cognitive Architectures for Language Agents (CoALA) *(New — Essential)*
- **Citation:** Theodore R. Sumers, Shunyu Yao, Karthik Narasimhan, Thomas L. Griffiths. *Cognitive Architectures for Language Agents*. Transactions on Machine Learning Research (TMLR), 2024. `arXiv:2309.02427v3` (27 Mar 2024).
- **Direct Link:** [arXiv:2309.02427](https://arxiv.org/abs/2309.02427)
- **Access Status:** `OPEN ACCESS (FULL PDF & HTML)`
- **Evidence Quality:** High (Unifying Taxonomy & Conceptual Framework).
- **Core Mechanism & Findings:** Formalizes LLM agents using cognitive science primitives: modular memories (working, episodic, semantic, procedural), structured action spaces (internal memory/reasoning actions vs. external grounding actions), and generalized decision cycles (retrieval → reasoning/planning → learning).
- **VESPER Relevance:** Directly bridges classical Soar (`S01`) with modern LLM agents (`S04`–`S07`), validating VESPER's choice not to separate memory stores unnecessarily.
- **VESPER Mapping:** Strengthens `M01`, `M03`, `M06`.
- **Priority:** `essential`

### 1.3 Fundamentals of Active Inference *(Baseline Retained — Later)*
- **Citation:** Sanjeev V. Namjoshi. *Fundamentals of Active Inference: Principles, Algorithms, and Applications of the Free Energy Principle for Engineers*. The MIT Press, Mar 2026. ISBN `9780262050951`.
- **Direct Link:** [MIT Press Bookstore](https://mitpressbookstore.mit.edu/book/9780262050951)
- **Access Status:** `RESTRICTED / PAYWALLED` (Publisher synopsis & Active Inference Institute companion resources verified).
- **Evidence Quality:** High (Engineering Formulation).
- **Core Mechanism & Findings:** Discrete and continuous state-space active inference minimizing variational and expected free energy (balancing epistemic information gain with pragmatic goal-seeking).
- **VESPER Mapping:** `M04` (Heuristic Epistemic-Pragmatic Action Selector).
- **Priority:** `later`

---

## Domain 2: Memory Systems, Consolidation & Continual Learning

### 2.1 MemGPT: Towards LLMs as Operating Systems *(Baseline Retained — Essential)*
- **Citation:** Charles Packer, Sarah Wooders, Kevin Lin, Vivian Fang, Shishir G. Patil, Ion Stoica, Joseph E. Gonzalez. `arXiv:2310.08560v2` (12 Feb 2024).
- **Direct Link:** [arXiv:2310.08560](https://arxiv.org/abs/2310.08560)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Systems Architecture).
- **Core Mechanism & Findings:** OS-inspired tiered virtual context (System Invariants, Working Context, FIFO Queue) backed by Recall DB and Archival Vector Store via explicit tool calls and heartbeat control.
- **VESPER Mapping:** `M03` (Hierarchical Virtual-Context Memory Paging), `M14` (Read-only invariants).
- **Priority:** `essential`

### 2.2 Experience Replay for Continual Learning (CLEAR) *(Baseline Retained — Essential)*
- **Citation:** David Rolnick, Arun Ahuja, Jonathan Schwarz, Timothy P. Lillicrap, Greg Wayne. NeurIPS 2019. `arXiv:1811.11682v2` (26 Nov 2019).
- **Direct Link:** [arXiv:1811.11682](https://arxiv.org/abs/1811.11682)
- **Access Status:** `OPEN ACCESS (FULL PDF & HTML)`
- **Evidence Quality:** High (Empirical RL).
- **Core Mechanism & Findings:** Reservoir sampling replay buffer (50/50 novel/replay) with KL policy cloning and $L_2$ value cloning; prevents catastrophic forgetting without explicit task boundaries.
- **VESPER Mapping:** `M07` (Selective Experience Replay & Consolidated Buffer).
- **Priority:** `essential`

### 2.3 Generative Agents: Interactive Simulacra of Human Behavior *(New — Useful)*
- **Citation:** Joon Sung Park, Joseph C. O'Brien, Carrie J. Cai, Meredith Ringel Morris, Percy Liang, Michael S. Bernstein. ACM UIST 2023. `arXiv:2304.03442`.
- **Direct Link:** [arXiv:2304.03442](https://arxiv.org/abs/2304.03442)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Empirical Memory Architecture).
- **Core Mechanism & Findings:** Memory stream scoring by **recency**, **importance**, and **relevance**, combined with periodic higher-level reflection synthesis.
- **VESPER Relevance:** Provides the exact retrieval weighting formula for `M03` recall storage and `M05` episodic reflection consolidation without requiring a separate memory daemon.
- **Priority:** `useful`

---

## Domain 3: Automatic Skill Acquisition, Discovery, Composition & Reuse

### 3.1 Voyager: An Open-Ended Embodied Agent with Large Language Models *(Baseline Retained — Essential)*
- **Citation:** Guanzhi Wang et al. `arXiv:2305.16291v2` (19 Oct 2023).
- **Direct Link:** [arXiv:2305.16291](https://arxiv.org/abs/2305.16291)
- **Access Status:** `OPEN ACCESS (FULL HTML & PDF)`
- **Evidence Quality:** High (Empirical Agentic Architecture).
- **Core Mechanism & Findings:** Automatic curriculum + self-verified executable skill library indexed by embedding. Removing curriculum drops discoveries by 93%; removing self-verification drops them by 73%.
- **VESPER Mapping:** `M06` (Executable Skill Library), `M09` (Curriculum Scheduler).
- **Priority:** `essential`

### 3.2 Agent Workflow Memory (AWM) *(New — Essential)*
- **Citation:** Zora Zhiruo Wang, Jiayuan Mao, Daniel Fried, Graham Neubig. *Agent Workflow Memory*. `arXiv:2409.07429` (2024 / ICLR 2025).
- **Direct Link:** [arXiv:2409.07429](https://arxiv.org/abs/2409.07429)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Empirical Web/Tool Benchmarks — Mind2Web, WebArena).
- **Core Mechanism & Findings:** Induces reusable **workflow routines** from successful agent trajectories both offline and online, storing abstract parameterized workflows in memory for immediate reuse on new tasks. Improves success rates significantly with fewer steps.
- **VESPER Relevance:** Directly strengthens `M02` (Chunking) and `M06` (Skill Library) by enabling **declarative workflow reuse** when full executable Python code generation is overkill.
- **Priority:** `essential`

---

## Domain 4: Reflection, Experiential Learning & Self-Evolution

### 4.1 Reflexion: Language Agents with Verbal Reinforcement Learning *(Baseline Retained — Essential)*
- **Citation:** Noah Shinn et al. NeurIPS 2023. `arXiv:2303.11366v4` (10 Oct 2023).
- **Direct Link:** [arXiv:2303.11366](https://arxiv.org/abs/2303.11366)
- **Access Status:** `OPEN ACCESS (FULL PDF & OPENREVIEW)`
- **Evidence Quality:** High (Empirical Language RL).
- **Core Mechanism & Findings:** Actor-Evaluator-SelfReflector loop converting environment/test feedback into episodic verbal critiques without weight updates.
- **VESPER Mapping:** `M05` (Reflexion Verbal RL Buffer).
- **Priority:** `essential`

### 4.2 Self-Evolving Coding Agents (2026 Survey & Self-HPO) *(Baseline Retained — Essential)*
- **Citations:**
  - Hao Zhou et al. *Self-Evolving Coding Agents*. `arXiv:2608.03392v4` (24 Sep 2026). [arXiv:2608.03392](https://arxiv.org/abs/2608.03392)
  - Zhepei Wei et al. *Self-Evolving Coding Agents via Harness-Policy Optimization (Self-HPO)*. `arXiv:2610.22791v1` (16 Oct 2026). [arXiv:2610.22791](https://arxiv.org/abs/2610.22791)
- **Access Status:** `OPEN ACCESS (FULL HTML & PDF)`
- **Evidence Quality:** High (2026 State-of-the-Art Taxonomy & Empirical Framework).
- **Core Mechanism & Findings:** Formalizes Assets Self-Evolution $\mathcal{S}_t = (\mathcal{M}_t, \mathcal{K}_t, \mathcal{T}_t, \mathcal{C}_t)$ and alternating Harness-Policy Optimization (H-step / P-step). Requires matched compute, held-out tasks, and longitudinal evaluation.
- **VESPER Mapping:** `M10` (Sandboxed Self-Evolving Pipeline), `M11` (Evaluation Gate).
- **Priority:** `essential`

### 4.3 Large Language Models Cannot Self-Correct Reasoning Yet *(New — Essential Negative Finding)*
- **Citation:** Jie Huang, Xinyun Chen, Swaroop Mishra, Huaixiu Steven Zheng, Adams Wei Yu, Xinying Song, Denny Zhou. ICLR 2024. `arXiv:2310.01798`.
- **Direct Link:** [arXiv:2310.01798](https://arxiv.org/abs/2310.01798)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Rigorous Empirical Negative Result).
- **Core Mechanism & Findings:** Demonstrates that intrinsic LLM self-correction **without external ground-truth feedback** (tests, compilers, calculators, real market outcomes) frequently **degrades** performance rather than improving it.
- **VESPER Relevance:** Critical guardrail for `M05` (Reflexion) and `M10` (Self-Evolution): **Never permit ungrounded self-critique to update memory or promote Skills.** All updates must be anchored to deterministic external evaluators.
- **Priority:** `essential`

---

## Domain 5: RAG, Knowledge Graphs, Hybrid Retrieval & Provenance

### 5.1 Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks *(Baseline Retained — Essential)*
- **Citation:** Patrick Lewis et al. NeurIPS 2020. `arXiv:2005.11401v4` (12 Apr 2021).
- **Direct Link:** [arXiv:2005.11401](https://arxiv.org/abs/2005.11401)
- **Access Status:** `OPEN ACCESS (FULL HTML & PDF)`
- **Evidence Quality:** High (Foundational NLP).
- **VESPER Mapping:** `M08` (Hybrid Provenance-Aware RAG).
- **Priority:** `essential`

### 5.2 GraphRAG: From Local to Global *(New — Later / Selective Reject)*
- **Citation:** Darren Edge et al. Microsoft Research, 2024. `arXiv:2404.16130`.
- **Direct Link:** [arXiv:2404.16130](https://arxiv.org/abs/2404.16130)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Empirical QA Synthesis).
- **Core Mechanism & Findings:** Builds LLM-extracted entity knowledge graphs and hierarchical community summaries for global sensemaking queries.
- **VESPER Relevance:** Confirms why `M15` (heavyweight standalone Graph DB) should remain **rejected** for core hot-path retrieval; GraphRAG's indexing token cost is high. Use lightweight relational provenance links inside `M08` instead.
- **Priority:** `later`

---

## Domain 6: Closed-Loop Adaptation, Planning & Uncertainty

### 6.1 Tree of Thoughts / ReAct *(New — Useful)*
- **Citation:** Shunyu Yao et al. *ReAct: Synergizing Reasoning and Acting in Language Models*. ICLR 2023. `arXiv:2210.03629`.
- **Direct Link:** [arXiv:2210.03629](https://arxiv.org/abs/2210.03629)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Foundational Agent Loop).
- **VESPER Relevance:** Grounding pattern for interleaved reasoning traces and tool calls inside `M01` impasse substates.
- **Priority:** `useful`

---

## Domain 7: Cognitive Evaluation, Generalization & Anti-Overfitting

### 7.1 SWE-bench & Real-World Agent Evaluation Standards *(New — Useful)*
- **Citation:** Carlos E. Jimenez et al. *SWE-bench: Can Language Models Resolve Real-World GitHub Issues?* ICLR 2024. `arXiv:2310.06770`.
- **Direct Link:** [arXiv:2310.06770](https://arxiv.org/abs/2310.06770)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Reproducible Execution-Based Benchmark).
- **VESPER Relevance:** Template for deterministic, execution-verified regression suites in `M11`.
- **Priority:** `useful`

---

## Domain 8: Risk-Sensitive RL, CVaR & Financial Survival

### 8.1 The Probability of Backtest Overfitting *(Baseline Retained — Essential)*
- **Citation:** David H. Bailey, Jonathan M. Borwein, Marcos López de Prado, Qiji Jim Zhu. *Journal of Computational Finance*, 2017 (SSRN `2326253`).
- **Access Status:** `LITERATURE STANDARD` (Requires final PDF verification for exact numerical edge cases).
- **VESPER Mapping:** `M12` (CSCV & PBO Overfitting Detector).
- **Priority:** `essential`

### 8.2 Risk-Sensitive Reward-Free Reinforcement Learning with CVaR *(Baseline Retained — Essential)*
- **Citation:** Xinyi Ni, Guanlin Liu, Lifeng Lai. ICML 2024, PMLR Vol. 235, pp. 37999–38017.
- **Direct Link:** [ICML 2024 Slides PDF](https://icml.cc/media/icml-2024/Slides/33831_jDJgkLo.pdf)
- **Access Status:** `OPEN ACCESS (OFFICIAL SLIDES & PROCEEDINGS)`
- **VESPER Mapping:** `M13` (CVaR Tail-Risk & Capital-Survival Policy Constraint).
- **Priority:** `essential`

### 8.3 The Deflated Sharpe Ratio (DSR) *(New — Essential)*
- **Citation:** David H. Bailey & Marcos López de Prado. *The Deflated Sharpe Ratio: Correcting for Selection Bias, Backtest Overfitting, and Non-Normality*. *Journal of Portfolio Management*, 40(5), 94–107, 2014.
- **Access Status:** `LITERATURE STANDARD` (Complements PBO).
- **VESPER Relevance:** Directly strengthens `M12` by penalizing Sharpe ratios for **skewness, kurtosis (fat tails), and total number of agent-tested strategy trials**.
- **Priority:** `essential`

---

## Domain 9: Efficient Agent Architectures & Scalability

### 9.1 FrugalGPT & Cascaded Model Routing *(New — Useful)*
- **Citation:** Lingjiao Chen, Matei Zaharia, James Zou. *FrugalGPT: How to Use Large Language Models While Reducing Cost and Improving Performance*. `arXiv:2305.05176` (2023).
- **Direct Link:** [arXiv:2305.05176](https://arxiv.org/abs/2305.05176)
- **Access Status:** `OPEN ACCESS (FULL PDF)`
- **Evidence Quality:** High (Empirical Cost-Performance Frontier).
- **VESPER Relevance:** Pairs naturally with `M01` (Soar impasse dispatcher): route routine skill execution and memory formatting to fast/cheap models, escalating to frontier reasoning models **only on impasse**.
- **Priority:** `useful`