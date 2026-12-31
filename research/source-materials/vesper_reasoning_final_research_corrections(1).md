# VESPER Reasoning Engine — Final Research Corrections & Independent Audit

**Scope:** Independent audit of the three supplemental artifacts (`REASONING_GAP_ANALYSIS.md`, `REASONING_RESEARCH_SUPPLEMENT.md`, and `REASONING_SUPPLEMENT.json`) against primary publications and the baseline VESPER Reasoning package (`REASONING_SOURCE_CATALOG.md`, `REASONING_KNOWLEDGE_BASE.md`, `REASONING_MECHANISMS.json`, `REASONING_MODEL.md`, `REASONING_EVALUATION.json`).

**Epistemic Tags Used Throughout:**
- `[VERIFIED]` — Confirmed against primary paper metadata, venue record, or original empirical table.
- `[CORRECTION]` — Substantive error, overclaim, duplication, or missing qualification in the supplemental files.
- `[PROVISIONAL]` — Engineering heuristic or ungrounded numeric cutoff (not derived from a cited theorem or empirical optimum).
- `[RECOMMENDATION]` — Concrete design update for VESPER v1.1.

---

## 1. Verified Corrections & Bibliographic / Structural Audit

### 1.1 Split-Schema & Duplication Defect in `REASONING_SUPPLEMENT.json`
- **`[CORRECTION]`** In the previous session, two distinct versions of `REASONING_SUPPLEMENT.json` were emitted back-to-back (one wrapped in a Markdown code block with `MECH-SUP-001..006` and escaped brackets `\[`, and a second JSON file with `SUP-MECH-001..006` and different `SUP-001..SUP-016` citations).
- **Impact:** Downstream tooling parsing `REASONING_SUPPLEMENT.json` would hit broken references (`SUP-003` meant *CoVe* in the Markdown supplement but *s1* in the second JSON file) and invalid JSON syntax in the Markdown-wrapped variant.
- **`[RECOMMENDATION]`** Canonicalize into a single namespace before implementation:
  - Keep `SUP-001`–`SUP-012` strictly for the *research-supplement Markdown* series (`Least-to-Most`, `Plan-and-Solve`, `CoVe`, `GenRM`, `s1`, `STaR`, `Quiet-STaR`, `Tayebati 2025`, `IJCAI 2026 Adaptive Conformal SE`, `arXiv:2607.04430`, `arXiv:2507.04562`, `arXiv:2608.20304`).
  - Re-index the *second JSON* unique additions as `SUP-013`–`SUP-025` (`Quach 2024`, `Cherian 2024`, `Wu 2024/2025`, `Setlur 2025`, `Uesato 2022`, `Cobbe 2021`, `Lanham 2023`, `Xiong 2024`, `Lin 2024`, `Didolkar 2024`, `ForecastBench 2025`, `Halawi 2024`, `MacLean/Thorp/Ziemba 2011`, `TradingAgents 2025`).

### 1.2 Bibliographic & Evidence-Grade Corrections
- **`[CORRECTION]` `SUP-005` (`s1`, Muennighoff et al. 2025, `arXiv:2501.19393`):**
  - *Original supplement:* Listed as `"arXiv preprint"` (Grade B).
  - *Verified status:* Accepted and published at **EMNLP 2025** (`aclanthology.org/2025.emnlp-main.1025.pdf`). Upgrade venue metadata to EMNLP 2025 (Grade A) while retaining the *domain-scope limit* (closed-form competition math/science, not noisy financial markets).
- **`[CORRECTION]` `SUP-012` (`arXiv:2608.20304`, Aug 2026 — Calibration-Induced Degeneracy):**
  - *Original supplement:* Proposed promoting `MECH-SUP-003` (*Calibration-Viability Feature Checkpoint*) to **`priority: "essential"`** inside `MECH-007`.
  - *Verified status:* Single-author preprint with **zero external replication** (Grade C). Promoting a Grade-C single-study mechanism to an `essential` v1 release blocker overstates the evidence. Downgrade to **`priority: "useful"`** (good engineering sanity check, not a scientifically settled blocker).
- **`[CORRECTION]` `SUP-011` (`arXiv:2507.04562`, Metaculus vs Superforecasters):**
  - *Original supplement:* Contrasted `o3` (`BS=0.1352`) vs superforecasters (`BS=0.0225`) as a general warning against LLM forecasting.
  - *Missing qualification:* The reported gap is heavily affected by **small/uneven category slices**, horizon selection, and information-cutoff differences (`AskNews` snapshot vs live human research). It supports humility against sophisticated market participants, *not* a universal fixed ratio between LLM and human Brier scores.

---

## 2. Missing Qualifications & Corrected Technical Interpretations

### 2.1 Conformal Abstention, `mFDR`, and Regime Shifts (`SUP-008`, `SUP-009`, `SUP-010`, `SUP-013/014`)
- **`[VERIFIED]`** Conformal prediction (`Quach et al. 2024`, `Cherian et al. 2024`) and fixed-sequence `mFDR` abstention (`arXiv:2607.04430`) provide **finite-sample validity (`1 - δ`) strictly under exchangeability** between the calibration set and the test point.
- **`[CORRECTION]`** Both supplemental files understate how severely **financial markets violate exchangeability**:
  - Volatility clustering, earnings announcements, central-bank pivots, liquidity droughts, and structural regime breaks all create **non-exchangeable covariate and concept shift**.
  - Under regime shift, a conformal threshold `t*` calibrated during low-volatility periods **does not guarantee** `P(E = 1 | U <= t*) <= α`.
- **`[RECOMMENDATION]`** Treat conformal abstention as an **adaptive lower-bound risk screen** calibrated on **rolling/volatility-matched windows**, never as a mathematical safety guarantee replacing hard deterministic `L1` exposure/drawdown caps.

### 2.2 `CoVe` (Chain-of-Verification, `SUP-003`, `arXiv:2309.11495`)
- **`[VERIFIED]`** Factored and 2-step `CoVe` execution (answering verification questions without attending to the baseline draft) reduces **factual hallucination** on entity/list tasks (Wikidata, MultiSpanQA, FactScore).
- **`[CORRECTION]`** Claims that `CoVe` generalizes cleanly to **financial verification** exceed the original evidence:
  - `CoVe` assumes the verifier has access to either correct parametric knowledge or reliable ground-truth retrieval. If `MECH-004` returns **stale, conflicting, or absent market data**, factored `CoVe` cannot recover the truth.
  - `CoVe` does **not** reliably catch *arithmetic sign errors, covariance double-counting, or invalid economic causality*. Keep `L1` deterministic Python checks primary.

### 2.3 `GenRM` & Majority Voting (`SUP-004`, `arXiv:2408.15240`)
- **`[VERIFIED]`** Next-token generative verifiers (`GenRM`) outperform discriminative classifiers and DPO verifiers on tested algorithmic/math Best-of-N setups and benefit from majority voting over verification rationales.
- **`[CORRECTION]`** Two overclaims must be corrected:
  1. The reported `5% → 45.3%` jump occurred on a **specific synthetic/algorithmic reasoning slice**, not open-ended decision-making under uncertainty.
  2. Majority voting over `K` verification rationales scales inference cost linearly (`K×`), and **fails under correlated error modes** (e.g., all sampled rationales sharing the same flawed market assumption).

### 2.4 Unjustified Magic Thresholds (`100` Calibration Samples & `2,000` ADRs)
- **`[CORRECTION]` `N >= 100` Calibration Samples:**
  - *Status:* **`[PROVISIONAL]`** engineering choice, **not** derived from conformal theory or Platt/isotonic scaling theorems.
  - *Technical reality:* With `N = 100`, finite-sample confidence bands around tail error rates (`α = 0.05` or `0.10`) and 10-bin `ECE` (`~10` samples per bin) are extremely wide. Isotonic regression overfits noticeably below several hundred samples per regime.
- **`[CORRECTION]` `N >= 2,000` Audited ADRs for Learned PRMs / `GenRM`:**
  - *Status:* **`[PROVISIONAL]`** engineering heuristic, **not** a literature-backed sample-complexity requirement.
  - *Technical reality:* `PRM800K` used ~800k step labels for general math, while `s1` achieved strong test-time gains with `1,000` curated traces on narrow competition math. Domain-specific verifier sample needs depend heavily on **error-type diversity, label noise, and base-model strength**.
- **`[RECOMMENDATION]`** Replace fixed magic numbers with **uncertainty-width gates** (e.g., *"enable isotonic calibration only when out-of-sample Brier beats conservative static haircut with 95% bootstrap CI > 0"*; *"trigger `GenRM` pilot only when labeled error traces cover all critical `L1/L2` failure modes with measurable holdout F1 gain"*).

### 2.5 Other Arbitrary Thresholds Across the Package
The following numeric cutoffs are **`[PROVISIONAL]` engineering priors**, not scientific requirements:
- `l3_critic_overall_f1 >= 0.78`
- `agreement_ratio >= 0.80` (for `K=5` voting quorum)
- `avg_token_reduction >= 0.60`
- `destroy_to_create_ratio <= 0.80` (`Flip-Test`)
- `Bias Flip Rate <= 0.05`
- `ECE <= 0.07` and `Brier Skill Score > 0.05`

---

## 3. Mechanism-Level Additions, Modifications, or Removals

| Mechanism | Change | Reason |
|---|---|---|
| `MECH-001` (DAG Decomposition) | **Modify** | Add lightweight `Plan-and-Solve` / `Least-to-Most` sequential fast-path (`SUP-001`/`SUP-002`) for `Tier 1.5/2` tasks that have strict linear dependencies and no parallel I/O. |
| `MECH-005` (`L3` Blind Critic) | **Modify** | Explicitly require **Factored `CoVe`** isolation (`SUP-003`) for factual claim audits (question generation decoupled from draft answer). Keep `L1` Python invariants authoritative for math/risk. |
| `MECH-007` (Uncertainty & Calibration) | **Modify** | Incorporate **Black-Box Semantic Dispersion** (`SUP-020`/`SUP-021`, logprob-free) so the mechanism works across closed APIs. Layer **Conformal Selective Abstention** (`SUP-008`–`SUP-010`) strictly as a *rolling-window soft abstention screen*, not a hard exchangeability-free guarantee. |
| `MECH-010` (ADR Store) | **Add sub-check** | Add **Causal Artifact Faithfulness Audit** (`Lanham 2023` truncation/masking on a sampled 10% of `Tier 3` ADRs) to catch post-hoc rationalization of structured evidence refs. |
| `TradingAgents`-style Multi-Agent Role-Play | **Reject** | Confirm baseline rejection (`SRC-016`–`SRC-018`); do not adopt homogeneous multi-agent role-play trading frameworks without passing Flip-Test and net-of-cost realism. |

---

## 4. Corrected Assumptions, Dependencies & Limitations

- **Dependency fix (`MECH-SUP-002` Conformal Gate):** Depends on **resolved, non-overlapping outcome windows** and **regime tagging** from `MECH-010`—not merely raw ADR count. Overlapping 30-day trade horizons are strongly correlated and reduce effective sample size (`N_eff << N`).
- **Dependency fix (`MECH-SUP-005` `GenRM`):** Depends on **balanced positive/negative step-error rationales** verified independently by `L1/L2` or human audit—never self-generated ungrounded rationales (`STaR` risk of reinforcing lucky bad processes).
- **Updated limitation on `s1` budget forcing (`SUP-005`):** Forcing longer thinking via appended `"Wait"` tokens can **increase overthinking waste** (`SRC-020`) on trivial tasks and offers zero protection against missing live market data. Never enable unconditional budget forcing in `Tier 0/1`.

---

## 5. Remaining Unresolved Research Gaps

1. **Non-Exchangeable Conformal Bounds for Heavy-Tailed Asset Returns:** No cited paper establishes reliable finite-sample `mFDR` guarantees across sudden correlation spikes and macro regime breaks.
2. **Causal Faithfulness of Structured JSON Artifacts:** `Lanham 2023` tests natural-language CoT truncation; systematic benchmarks measuring *post-hoc evidence-ID cherry-picking* in structured financial ADRs do not yet exist.
3. **Effective Sample Size (`N_eff`) Under Overlapping Horizons:** Calibration rules for rolling overlapping forecasts (e.g., concurrent 7–90 day equity/crypto catalysts) remain an open applied statistics problem inside VESPER.
4. **External Replication of Calibration-Induced Degeneracy (`arXiv:2608.20304`):** Requires independent reproduction across additional asset classes, horizons, and model families.

---

## 6. Final Disposition of Every Supplemental Mechanism

| ID | Mechanism Name | Final Disposition | Priority | Rationale |
|---|---|---|---|---|
| `MECH-SUP-001` | Factored Chain-of-Verification (`CoVe`) Claim Auditing | **revise** | `essential` | Retain isolated question-answering verification inside `MECH-005`, but restrict scope strictly to *factual/provenance claims* (not arithmetic or economic causality). |
| `MECH-SUP-002` | Conformal Selective Abstention Gate (`mFDR` Control) | **revise** | `useful` | Valuable upgrade over arbitrary entropy thresholds, but **must** be bounded by rolling regime windows and backed by hard `L1` survival caps due to financial non-exchangeability. |
| `MECH-SUP-003` | Calibration-Viability Feature Checkpoint | **revise** | `useful` | Downgraded from `essential` to `useful`: practical engineering sanity check to kill useless paid LLM features, even though `arXiv:2608.20304` is single-author Grade C. |
| `MECH-SUP-004` | Linear Decomposition Fast-Path (`Plan-and-Solve` / `Least-to-Most`) | **retain** | `useful` | Low-complexity, peer-reviewed (`ACL`/`ICLR 2023`) baseline that avoids DAG orchestration overhead on linear `Tier 1.5/2` tasks. |
| `MECH-SUP-005` | Generative Verifier (`GenRM`) & Majority-Voted Verification | **defer** | `later` | Stronger candidate than discriminative PRMs, but requires curated domain error rationales and higher inference cost; replace fixed `2,000-ADR` trigger with holdout F1 & failure-coverage gate. |
| `MECH-SUP-006` | Superforecaster-Anchored Forecasting Calibration Benchmark | **retain** | `useful` | Prevents overconfidence from beating naive climatology alone; implement via post-cutoff forward-resolving questions (`ForecastBench` pattern). |
| `SUP-MECH-001` | Conformal Prediction-Set Gating (`Quach`/`Cherian`) | **revise** (merge into `MECH-SUP-002`) | `useful` | Duplicate conformal abstraction; consolidate into a single Conformal Abstention module rather than maintaining two parallel implementations. |
| `SUP-MECH-002` | Process Advantage Scoring (`PAV`, `Setlur 2025`) | **defer** | `later` | Theoretically strong progress-delta formulation, but requires substantial labeled step transitions; defer alongside `GenRM`. |
| `SUP-MECH-003` | Causal Artifact Faithfulness Audits (`Lanham 2023`) | **retain** | `essential` | Directly closes the gap of post-hoc evidence cherry-picking in structured ADRs; run on a sampled subset of `Tier 3` decisions. |
| `SUP-MECH-004` | Black-Box Semantic Dispersion (Logprob-Free Uncertainty) | **retain** | `essential` | Necessary operationalization so `MECH-007` functions reliably on closed-weight commercial APIs without token logprobs. |
| `SUP-MECH-005` | Metacognitive Skill-Labeling & Exemplar Routing | **retain** | `useful` | Cleanly bridges `MECH-001` decomposition with VESPER's reusable Skill library and lowers execution cost. |
| `SUP-MECH-006` | Dynamic Contamination-Free Forecasting & Outside-View Check | **retain** | `essential` | Eliminates lookahead contamination in evaluation and enforces Chopra & Ziemba / fractional-Kelly sensitivity discipline on mean estimates. |