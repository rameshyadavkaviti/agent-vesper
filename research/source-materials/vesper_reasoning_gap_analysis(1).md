# VESPER Reasoning Engine — Independent Deep-Research Gap Analysis

This independent audit evaluates the existing VESPER reasoning research package (`REASONING_SOURCE_CATALOG.md`, `REASONING_KNOWLEDGE_BASE.md`, `REASONING_MECHANISMS.json`, `REASONING_MODEL.md`, `REASONING_EVALUATION.json`, and `REASONING_RESEARCH_GAPS.md`) against primary literature, reproducible implementations, and 2023–2026 findings.

## 1. Missing Foundational & Recent Research (High Impact)

| Missing Domain | Why It Matters to VESPER | Primary Literature Identified (Not in Original Catalog) |
|---|---|---|
| **Conformal Prediction & Finite-Sample Abstention Guarantees** | VESPER's `MECH-007` and `REASONING_EVALUATION.json` rely on heuristic thresholds (`semantic_entropy`, Platt/isotonic calibration after `N=100` forecasts, and manual `agreement_ratio >= 0.80`). Without distribution-free statistical bounds, acceptance-conditioned error rates (`P(error | accepted)`) have **zero finite-sample guarantee**. | `IJCAI 2026` Adaptive Conformal Semantic Entropy; `arXiv:2607.04430` (CIC / Uncertainty-Aware Abstention); `arXiv:2502.06884` (Tayebati et al., Conformal Abstention Policies). |
| **Factored Claim-Level Verification (`CoVe`)** | `MECH-005` correctly separates proposer and verifier context windows, but cites only `PRM800K`/`ProcessBench` and multi-agent debate negatives. It omits **Chain-of-Verification (`CoVe`)**, which provides the cleanest empirical blueprint for *factored* claim-to-question verification without attending to the initial draft. | Dhuliawala et al. (`Findings of ACL 2024`, `arXiv:2309.11495`, `2024.findings-acl.212`). |
| **Generative Verifiers (`GenRM`) vs Discriminative PRMs** | The original package defers *discriminative* neural PRMs (`SRC-012`), implicitly treating neural verifiers as binary classifiers. It omits **Generative Verifiers (`GenRM`)**, which train next-token verification jointly with generation and scale test-time verification via majority voting. | Zhang et al. (`ICLR 2025`, `arXiv:2408.15240`). |
| **Explicit Decomposition Baselines (`Least-to-Most`, `Plan-and-Solve`)** | `MECH-001` jumps straight from linear `CoT` to `ToT`/`GoT` DAGs. It omits the simpler, empirically cheaper linear decomposition baselines that eliminate missing-step and calculation errors before paying DAG orchestration overhead. | Zhou et al. (`ICLR 2023`, `arXiv:2205.10625`); Wang et al. (`ACL 2023`, `arXiv:2305.04091`). |
| **Simple Test-Time Scaling & Budget Forcing (`s1`)** | `MECH-009` enforces hard upper token caps ("overthinking brake"), but omits *lower-bound/adaptive budget forcing* and curated high-difficulty seed sets (`s1K`, which includes `s1-prob` and `s1-teasers` quantitative trading problems). | Muennighoff et al. (`arXiv:2501.19393`, `github.com/simplescaling/s1`). |
| **Self-Bootstrapping & Implicit Thought (`STaR`, `Quiet-STaR`)** | The original package stores only ADRs and Skills, missing the foundational literature on how models learn reusable rationales from text and task outcomes (important for *why* VESPER's zero-CoT audit policy must also prevent unverified ADR rationales from poisoning Skill/weight distillation). | Zelikman et al. (`STaR`, `arXiv:2203.14465`); Zelikman et al. (`Quiet-STaR`, `arXiv:2403.09629`). |
| **Live Real-World LLM Forecasting vs Human Superforecasters** | `REASONING_EVALUATION.json` sets an arbitrary target of `Brier <= 0.20` and `Brier Skill Score > 0.05` without grounding in empirical out-of-sample frontier LLM forecasting benchmarks against human superforecasters. | `arXiv:2507.04562` (464 Metaculus out-of-sample questions, 2024–2025). |
| **Calibration-Induced Degeneracy in Financial LLM Features** | `MECH-007` assumes LLM-generated signals remain active after calibration. Recent financial forecasting evidence shows post-hoc calibration can assign **zero weight** to expensive LLM semantic scores while trivial features (e.g., headline volume) outperform them. | `arXiv:2608.20304` (Aug 2026). |

## 2. Unverified Claims, Weak Evidence & Internal Contradictions

1. **Arbitrary Hard-Coded Thresholds Disguised as Engineering Standards:**
   - `REASONING_EVALUATION.json` mandates `l3_critic_overall_f1 >= 0.78`, `agreement_ratio >= 0.80`, `avg_token_reduction >= 0.60`, and `destroy_to_create_ratio <= 0.80`. **Evidence audit:** None of these exact numeric cutoffs are derived from a cited paper or empirical baseline; they are *engineering interpretations* that should be explicitly labeled as initial priors subject to calibration.
2. **Conflating Binary Forecasting Calibration (`BS <= 0.20`) with Financial Survival:**
   - In real-world forecasting (`arXiv:2507.04562`), frontier models (`o3`: `0.1352` mean Brier on a Metaculus subset) beat random baselines yet still **badly trail human superforecasters (`0.0225`)**. Setting `BS <= 0.20` as a green-light target for `Tier 3` capital deployment risks severe adverse selection against informed market participants.
3. **Unexamined Cost of Expensive LLM Features vs Trivial Baselines:**
   - The original `REASONING_MODEL.md` invokes `MECH-001`–`MECH-008` on `Tier 2/3` without requiring a **calibration-viability checkpoint** (`arXiv:2608.20304`) proving an LLM-extracted signal actually improves out-of-sample variance/return over a near-zero-cost baseline (e.g., headline count, implied vol, order-book imbalance).
4. **Incomplete Failure-Mode Coverage in `MECH-005` (`L3` Blind Critic):**
   - `CoVe` (`arXiv:2309.11495`) proves that verification collapses when the verifier attends to the baseline response. While `MECH-005` strips "proposer confidence and framing prose," it still passes the structured claims; it does not explicitly formalize **two-step/factored question-answering** where verification queries are executed *blind to the draft answer*.
5. **Exchangeability Assumption Blind Spot in Calibration (`MECH-007`):**
   - Both Platt/isotonic scaling and standard conformal prediction assume **exchangeability** between calibration and deployment data. In financial regime shifts, exchangeability breaks—requiring explicit shift-aware/adaptive conformal bounds (`IJCAI 2026`, `arXiv:2607.04430`) rather than static reliability curves.

## 3. Outdated or Incomplete Mechanism Designs

- **`MECH-001` (Decomposition):** Add a lightweight `Plan-and-Solve` (`arXiv:2305.04091`) / `Least-to-Most` (`arXiv:2205.10625`) fast-path inside `Tier 1.5/2` before instantiating full DAG orchestration.
- **`MECH-005` (Verification):** Replace vague "blind critic" instructions with **Factored `CoVe`** (`arXiv:2309.11495`) for factual claims and track **`GenRM`-style next-token verification** (`arXiv:2408.15240`) as the preferred future learned-verifier architecture over discriminative PRMs.
- **`MECH-007` (Uncertainty & Abstention):** Upgrade from heuristic thresholding to **Conformal Selective Abstention** (`arXiv:2607.04430`, `arXiv:2502.06884`) controlling the **acceptance-conditioned error rate (`mFDR`)** directly, paired with a mandatory **feature-viability check** (`arXiv:2608.20304`).
- **`REASONING_RESEARCH_GAPS.md` (Temporal Note):** No new claim should treat future-dated or single-author unrefereed preprints as settled consensus; `arXiv:2608.20304` itself explicitly notes same-author verification and lack of external replication.

## 4. Recommended Actions for VESPER v1.1
1. Add **Factored `CoVe`** claim-question isolation to `MECH-005 L2/L3`.
2. Add a **Calibration-Viability Checkpoint** to `MECH-007` / Skill promotion: perturb every LLM-derived feature before paying for historical backfills or live scoring.
3. Adopt **Conformal Selective Abstention (`mFDR` control)** on top of `semantic_entropy` once ≥100 exchangeable calibration samples exist per regime.
4. Re-benchmark `Tier 3` Brier target against **superforecaster / market-implied baselines** (`implied vol`, prediction markets) instead of naive climatology (`BSS > 0.05`).
5. Tag all ungrounded numeric thresholds in `REASONING_EVALUATION.json` as `design_prior_v1` to prevent confusing engineering targets with empirical guarantees.