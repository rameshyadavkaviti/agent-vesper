# VESPER Financial Intelligence — Research Gaps, Conflicts & Prioritized Agenda

## 1. Major Conflicting Findings & Unresolved Debates in Finance

| Debate / Conflict | Camp A (Positive Evidence) | Camp B (Negative / Qualifying Evidence) | VESPER Posture |
|---|---|---|---|
| **Complexity in Return Prediction** | Kelly, Malamud & Zhou (`FIN-SRC-042`, *JF* 2024): overparameterized ridge models with shrinkage can improve OOS Sharpe ("virtue of complexity"). | Gu, Kelly & Xiu (`FIN-SRC-041`), Grinsztajn et al. (`FIN-SRC-044`), DeMiguel et al. (`FIN-SRC-026`): simple regularized linear/tree models dominate noisy tabular data; estimation error kills complex optimization. | **Conservative:** Default to simple parsimonious models (`HAR-RV`, `TSMOM`, `Ridge`/`LightGBM`, `HRP`) until complexity proves statistically significant net-of-cost OOS superiority via DSR/PBO. |
| **VPIN as Crash Predictor** | Easley, López de Prado & O'Hara (`FIN-SRC-012`): VPIN surges signaled the 2010 Flash Crash and toxic flow regimes. | Andersen & Bondarenko (2014): VPIN predictive power is heavily sensitive to bulk-volume classification rules and bucket size; largely proxies volatility/volume. | **Adapted:** Use exact on-chain maker/taker side on Stellar SDEX (eliminating bulk classification error) and evaluate VPIN strictly *incrementally* over raw realized volatility and spread. |
| **Technical Analysis Predictability** | Lo, Mamaysky & Wang (`FIN-SRC-020`): kernel-smoothed chart patterns show statistical differences in conditional returns. | Sullivan, Timmermann & White (`FIN-SRC-021`): 7,846 tested rules collapse under data-snooping bootstrap control net of costs. | **Strict Filter:** Keep empirically validated momentum/trend/volatility (`FIN-SRC-018`, `FIN-SRC-019`, `FIN-SRC-024`); **reject** subjective chart-pattern folklore. |
| **LP Profitability in Constant-Product AMMs** | Practitioner DeFi dashboards quote high fee APRs on volatile pools. | Milionis et al. (`FIN-SRC-037`, LVR): passive LPs suffer systematic adverse-selection losses proportional to $\sigma^2/8$ whenever external reference prices move. | **Defensive:** Never assume AMM fee APR equals net profit; model `net_lp_ev = fee_apr - estimated_lvr` before any liquidity provision. |
| **Conformal Abstention Under Market Shifts** | Reasoning baseline (`SUP-008`–`SUP-010`): finite-sample coverage/mFDR guarantees. | Financial returns violate exchangeability during crashes and regime breaks (`FIN-SRC-005`, `FIN-SRC-033`). | **Layered Defense:** Rolling-window conformal bounds serve as a *soft risk screen* only; deterministic `L1` hard caps remain authoritative. |

---

## 2. Critical Knowledge & Data Gaps Specific to VESPER / Stellar

1. **Lack of Long-Horizon Peer-Reviewed Empirical Studies on Stellar SDEX & CAP-38 AMMs:**
   - Most DeFi microstructure research analyzes Uniswap v2/v3 on Ethereum or major CEX BTC/ETH books. Empirical estimates of Kyle's $\lambda$, adverse-selection decay, LVR magnitude, and arbitrage latency specifically on **Stellar SDEX + CAP-38 pools** (~5s ledger close, 30 bps fixed pool fee, atomic path payments) are virtually absent from peer-reviewed literature.
2. **Sparse Historical L2 Order-Book Archives for Stellar:**
   - Backtesting execution quality, queue position, and realistic slippage requires tick-by-tick/ledger-by-ledger order-book snapshots and resting-order cancellations. Standard OHLCV bars severely underestimate execution costs on thin SDEX pairs.
3. **Issuer Credit / Anchor Counterparty Risk Quantification:**
   - No standardized quantitative probability-of-default (PD) model exists for smaller Stellar anchors or asset issuers (depeg risk, regulatory freeze, clawback activation). Fundamental safety currently relies on deterministic flag checks + heuristic risk tiers rather than calibrated PD estimates.
4. **Effective Sample Size ($N_{\text{eff}}$) Under Overlapping Horizons & Regime Clustering:**
   - Evaluating rolling multi-day trades and calibrating probabilities (`MECH-007`) suffers from severe autocorrelation across concurrent positions, inflating naive $t$-statistics and shrinking true statistical power (echoing the Reasoning Engine's unresolved audit gap).
5. **Non-Stationary Optimal Fractional Kelly Coefficient:**
   - Classical fractional Kelly ($c \in [0.10, 0.25]$) assumes stationary return moments. When crypto volatility doubles or triples inside a single day, optimal sizing must adapt dynamically using forward-looking volatility/regime estimates without whipping in and out at maximum transaction cost.
6. **External Verification of Identifiers (`[VERIFY-URL]`):**
   - Because live network retrieval was unavailable in this session, exact publisher/SSRN URLs for `FIN-SRC-001`–`FIN-SRC-044` carry `[VERIFY-URL]` markers and should be validated via automated DOI/URL check during repository ingestion.

---

## 3. Prioritized Research & Data-Collection Roadmap

| Priority | Initiative | Expected Deliverable / Success Criterion |
|---|---|---|
| **P0 (Immediate)** | Build **Stellar Ledger Archiver** capturing L2 SDEX books, AMM pool reserves, trades (exact maker/taker), fees, and issuer flag changes. | Clean historical replay dataset spanning $\ge 90$ days across calm and volatile periods for XLM/USDC and top ecosystem pairs. |
| **P0 (Immediate)** | Empirically calibrate **Stellar Execution Impact & LVR Curves** (`FIN-MECH-013`, `FIN-MECH-014`). | Out-of-sample predicted vs realized slippage error bounded within acceptable tolerance on dry-run simulations. |
| **P1 (Short-Term)** | Run **Automated Link/DOI Verification** on `FINANCIAL_SOURCE_CATALOG.md` and legally archive accessible OA PDFs (`SSRN`/`arXiv`/`JFE`). | 100% resolved canonical identifiers and local checksums for all cited primary sources. |
| **P1 (Short-Term)** | Benchmark **Simple Baselines First**: `Hold Cash`, `1/N`, `TSMOM`, `HAR-RV`, and `HRP` on archived Stellar + CEX reference data. | Documented net-of-cost baseline Sharpe, Max Drawdown, CVaR, and turnover before adding any ML alpha model. |
| **P2 (Medium-Term)** | Design **Effective-Sample-Size-Adjusted DSR & Calibration** accounting for overlapping trade horizons (`N_eff`). | Unbiased confidence bands for rolling calibration and strategy promotion gates. |
| **P3 (Later)** | Investigate **Issuer/Anchor Depeg & Sentiment Anomaly Scoring** using Reasoning Engine `MECH-SUP-003` viability checkpoint. | Only keep paid LLM/sentiment features that beat trivial headline/on-chain volume count baselines out-of-sample. |