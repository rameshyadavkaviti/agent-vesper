{
  "schema_version": "1.0.0",
  "artifact": "REASONING_SUPPLEMENT",
  "system": "VESPER",
  "purpose": "Machine-readable supplemental mechanisms, evidence grades, limitations, and verified source references addressing gaps in core VESPER reasoning artifacts.",
  "new_sources": [
    { "id": "SUP-001", "title": "Least-to-Most Prompting Enables Complex Reasoning in Large Language Models", "year": 2023, "venue": "ICLR 2023", "url": "https://arxiv.org/abs/2205.10625", "grade": "A" },
    { "id": "SUP-002", "title": "Plan-and-Solve Prompting: Improving Zero-Shot Chain-of-Thought Reasoning by Large Language Models", "year": 2023, "venue": "ACL 2023", "url": "https://arxiv.org/abs/2305.04091", "grade": "A" },
    { "id": "SUP-003", "title": "Chain-of-Verification Reduces Hallucination in Large Language Models", "year": 2024, "venue": "Findings of ACL 2024", "url": "https://arxiv.org/abs/2309.11495", "grade": "A" },
    { "id": "SUP-004", "title": "Generative Verifiers: Reward Modeling as Next-Token Prediction", "year": 2025, "venue": "ICLR 2025", "url": "https://arxiv.org/abs/2408.15240", "grade": "A" },
    { "id": "SUP-005", "title": "s1: Simple test-time scaling", "year": 2025, "venue": "arXiv preprint", "url": "https://arxiv.org/abs/2501.19393", "grade": "B" },
    { "id": "SUP-006", "title": "STaR: Bootstrapping Reasoning With Reasoning", "year": 2022, "venue": "NeurIPS 2022", "url": "https://arxiv.org/abs/2203.14465", "grade": "A" },
    { "id": "SUP-007", "title": "Quiet-STaR: Language Models Can Teach Themselves to Think Before Speaking", "year": 2024, "venue": "arXiv preprint", "url": "https://arxiv.org/abs/2403.09629", "grade": "B" },
    { "id": "SUP-008", "title": "Learning Conformal Abstention Policies for Adaptive Risk Management", "year": 2025, "venue": "arXiv preprint", "url": "https://arxiv.org/abs/2502.06884", "grade": "B" },
    { "id": "SUP-009", "title": "LLMs Uncertainty Quantification via Adaptive Conformal Semantic Entropy", "year": 2026, "venue": "IJCAI 2026", "url": "https://ijcai.org/proceedings/2026/711", "grade": "A" },
    { "id": "SUP-010", "title": "Uncertainty-Aware Abstention in Large Language Models (CIC/mFDR)", "year": 2026, "venue": "arXiv preprint", "url": "https://arxiv.org/html/2607.04430v1", "grade": "B" },
    { "id": "SUP-011", "title": "Evaluating LLMs on Real-World Forecasting Against Human Superforecasters", "year": 2025, "venue": "arXiv preprint", "url": "https://arxiv.org/html/2507.04562v1", "grade": "B" },
    { "id": "SUP-012", "title": "Calibration-Induced Degeneracy in LLM Financial Forecasting", "year": 2026, "venue": "arXiv preprint", "url": "https://arxiv.org/html/2608.20304v1", "grade": "C" }
  ],
  "supplemental_mechanisms": [
    {
      "id": "MECH-SUP-001",
      "name": "Factored Chain-of-Verification (CoVe) Claim Auditing",
      "extends": "MECH-005",
      "priority": "essential",
      "source_ids": ["SUP-003"],
      "algorithm": [
        "1. Extract atomic factual claims from the draft structured output.",
        "2. Generate one self-contained verification question per claim.",
        "3. Execute each verification question in an isolated context WITHOUT the baseline draft answer (factored/2-step execution).",
        "4. Compare independent answers against the draft claims; flag mismatches or missing provenance for MECH-004 re-fetch or ABSTAIN."
      ],
      "evidence_type": "empirical",
      "limitations": ["Targets factual hallucinations rather than deep logical errors", "Cannot detect errors where underlying tool/model knowledge is absent"],
      "vesper_impact": "Prevents verifier confirmation bias when auditing earnings figures, covenants, dates, and fee schedules."
    },
    {
      "id": "MECH-SUP-002",
      "name": "Conformal Selective Abstention Gate (mFDR Control)",
      "extends": "MECH-007",
      "priority": "essential",
      "source_ids": ["SUP-008", "SUP-009", "SUP-010"],
      "algorithm": [
        "1. Rank historical calibration records by heuristic uncertainty score U(x) (e.g., adaptive semantic entropy).",
        "2. Compute fixed-sequence upper confidence bound on acceptance-conditioned error rate R(t) = P(E=1 | U <= t).",
        "3. Select maximum threshold t* satisfying R(t*) <= alpha with finite-sample confidence >= 1 - delta.",
        "4. At runtime, approve action ONLY if U(x) <= t*; otherwise emit ABSTAIN."
      ],
      "evidence_type": "theoretical_and_empirical",
      "limitations": ["Requires exchangeability between calibration and deployment data", "Degrades during abrupt financial regime breaks"],
      "vesper_impact": "Replaces arbitrary heuristic uncertainty cutoffs with statistically bounded selective risk control."
    },
    {
      "id": "MECH-SUP-003",
      "name": "Calibration-Viability Feature Checkpoint",
      "extends": "MECH-007",
      "priority": "essential",
      "source_ids": ["SUP-012"],
      "algorithm": [
        "1. Fit frozen calibration mapping on initial historical window.",
        "2. Perturb candidate LLM-derived semantic feature across prespecified range (without touching holdout outcomes).",
        "3. Compare active forecast delta against near-zero-cost baseline features (e.g., headline count, realized vol, order-book imbalance).",
        "4. Drop or disable LLM feature acquisition if calibrated weight collapses to zero or fails to beat trivial baseline."
      ],
      "evidence_type": "empirical_negative_finding",
      "limitations": ["Source SUP-012 is single-author and lacks external replication", "Requires periodic re-check as market regimes shift"],
      "vesper_impact": "Stops VESPER from burning inference budget on decorative LLM scores that add zero calibrated signal."
    },
    {
      "id": "MECH-SUP-004",
      "name": "Lightweight Linear Decomposition Fast-Path (Plan-and-Solve / Least-to-Most)",
      "extends": "MECH-001",
      "priority": "useful",
      "source_ids": ["SUP-001", "SUP-002"],
      "algorithm": [
        "1. For Tier 1.5/2 non-parallelizable queries, extract variables and ordered subproblems before computing.",
        "2. Execute sequentially passing prior outputs, routing arithmetic steps to Python sandbox.",
        "3. Escalate to full DAG orchestration only when parallel I/O or multi-hypothesis stress testing is required."
      ],
      "evidence_type": "empirical",
      "limitations": ["No backtracking on bad initial decomposition", "Not sufficient for high-stakes capital deployment"],
      "vesper_impact": "Lowers latency and orchestration overhead on intermediate analytical tasks."
    },
    {
      "id": "MECH-SUP-005",
      "name": "Generative Verifier (GenRM) & Majority-Voted Verification",
      "extends": "MECH-005",
      "priority": "later",
      "source_ids": ["SUP-004", "SUP-005"],
      "algorithm": [
        "1. Once >= 2,000 audited ADRs exist, train verifier via next-token prediction ('Yes'/'No' token probability conditioned on concise error-check rationale).",
        "2. At Tier 3 inference, apply majority voting over K verification rationales when base variance is high."
      ],
      "evidence_type": "empirical",
      "limitations": ["Requires high-quality synthetic or human-verified error rationales", "Higher test-time compute than deterministic L1/L2 checks"],
      "vesper_impact": "Superior long-term upgrade path over discriminative neural PRMs once internal ADR data reaches scale."
    },
    {
      "id": "MECH-SUP-006",
      "name": "Superforecaster-Anchored Forecasting Calibration Benchmark",
      "extends": "REASONING_EVALUATION",
      "priority": "useful",
      "source_ids": ["SUP-011"],
      "algorithm": [
        "1. Benchmark Tier 2/3 probabilistic forecasts on timestamped, leakage-free out-of-sample events.",
        "2. Compare Brier score against both naive climatology AND market-implied/superforecaster baselines (not random guessing)."
      ],
      "evidence_type": "empirical",
      "limitations": ["Public forecasting tournaments differ from continuous liquid asset pricing"],
      "vesper_impact": "Prevents premature confidence in LLM forecasting skill against sophisticated market participants."
    }
  ]
}