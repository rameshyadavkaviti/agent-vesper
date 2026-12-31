# VESPER Financial Intelligence — Structured Knowledge Base

## Epistemic Classification Key
Every finding is explicitly tagged to prevent confusing engineering priors or theoretical models with established empirical law:
- `[EST]` — **Established Empirical Evidence:** Replicated across multiple peer-reviewed studies and asset classes.
- `[EMP]` — **Empirical Estimate / Conditional Finding:** Validated in specific samples/markets; magnitude drifts across regimes.
- `[THY]` — **Theoretical / Mathematical Model:** Exact under stated axioms (e.g., Gaussianity, no-arbitrage, exchangeability).
- `[HYP]` — **Hypothesis / Weakly Validated Claim:** Plausible mechanism lacking robust net-of-cost OOS proof.
- `[NEG]` — **Negative Finding / Failed Approach:** Refuted or shown to degrade performance out-of-sample.
- `[ENG]` — **VESPER Engineering Rule:** Concrete design directive translating research into code/policy.

---

## 0. Reuse Boundary with VESPER Reasoning Engine
Financial Intelligence **does not re-implement** cognitive mechanisms already owned by the Reasoning Engine:
- **Reused from Reasoning:** `MECH-001` (DAG task decomposition), `MECH-004` (provenance-bound tool execution), `MECH-005` (`L1/L2/L3` independent verification + factored `CoVe` for factual claims), `MECH-007` (dual-channel uncertainty + black-box semantic dispersion), `MECH-008` (structural debiasing), `MECH-009` (adaptive CRU tiering), `MECH-010` (immutable zero-CoT ADR store + process-vs-outcome grading).
- **Important Reasoning Correction Inherited:** Financial returns violate **exchangeability**. Conformal abstention (`MECH-SUP-002`) is strictly a rolling-window soft screen, **never** a substitute for hard deterministic `L1` exposure/drawdown caps. Homogeneous multi-agent debate (`TradingAgents`-style role-play) remains **rejected**.

---

## 1. Domain A — Market Analysis (Microstructure, Liquidity, Regimes & Price Discovery)

### 1.1 Price Formation & Order-Book Microstructure
- `[THY/EST]` **Spread Decomposition (`FIN-SRC-003`, `FIN-SRC-011`):** Effective bid-ask spread compensates market makers for three costs: **adverse selection** (informed flow), **inventory risk**, and **order processing**. When informed flow risk spikes, rational market makers widen spreads and shrink quoted depth.
- `[EST]` **Order Flow Imbalance & Short-Horizon Impact (`FIN-SRC-010`, `FIN-SRC-013`):** Short-horizon mid-price changes scale approximately linearly with net Order Flow Imbalance (OFI): $\Delta P_t \approx \lambda \cdot \text{OFI}_t + \epsilon_t$, where $\lambda$ (Kyle's lambda) measures illiquidity.
- `[EMP/NEG]` **Flow Toxicity / VPIN (`FIN-SRC-012`):** Volume-synchronized buckets capture informed-flow surges preceding liquidity withdrawals, *but* empirical performance depends heavily on trade-classification accuracy and bucket sizing. On Stellar SDEX, exact maker/taker side is recorded on-chain (avoiding Lee-Ready misclassification error!).
- `[THY/EST]` **Illiquidity Proxies (`FIN-SRC-014`, `FIN-SRC-015`):** When full L2 history is unavailable, Amihud $\text{ILLIQ}_t = |R_t|/\text{DollarVol}_t$ provides a robust cross-sectional impact proxy; Roll's spread $2\sqrt{-\text{Cov}(\Delta p_t, \Delta p_{t-1})}$ fails during trending markets with positive autocorrelation.

### 1.2 Volatility Forecasting & Clustering
- `[EST]` **Volatility Clustering & Heavy Tails (`FIN-SRC-005`, `FIN-SRC-023`):** Asset returns exhibit near-zero autocorrelation in *levels* (weak predictability) but strong positive autocorrelation in *squared/absolute returns* (high volatility predictability) plus fat tails (excess kurtosis $\gg 0$).
- `[EST]` **Parsimonious Realized Volatility Benchmarks (`FIN-SRC-024`):** **HAR-RV** (daily, weekly, monthly lagged realized variance) and **EWMA / GARCH(1,1)** consistently match or beat complex deep-learning volatility forecasters while remaining interpretable and fast.

### 1.3 Market Regimes, Structural Breaks & Non-Stationarity
- `[EST]` **Regime Shifts & Correlation Breakdown (`FIN-SRC-005`, `FIN-SRC-033`):** During crisis/liquidity shocks, asset volatility spikes and cross-asset correlations converge toward $1.0$ (crypto altcoins and Stellar ecosystem tokens correlate tightly with BTC/ETH/XLM macro risk-off moves).
- `[EST]` **Event-Driven Sampling (`FIN-SRC-001`, `FIN-SRC-034`):** Financial time series sampled on fixed wall-clock intervals exhibit severe heteroskedasticity and non-normality. **Volume/dollar bars** and **CUSUM structural-break filters** yield closer-to-IID observations than naive clock-time bars.
- `[EMP]` **Bubble Detection (`FIN-SRC-035`):** Recursive right-tailed unit-root tests (GSADF/BSADF) identify explosive price dynamics in real time — valuable for crypto speculative manias, though timing the exact crash remains noisy.

### 1.4 Crypto & Stellar-Specific Market Structure
- `[THY/EST]` **Dual-Venue Liquidity (CLOB + AMM) (`FIN-SRC-036`, `FIN-SRC-039`):** Unlike traditional equities, Stellar Mainnet settles both a **native Central Limit Order Book (SDEX)** and **Constant-Product AMM Pools ($x \cdot y = k$, CAP-38, 30 bps fee)** atomically via path payments on ~5-second ledgers.
- `[EST]` **Cross-Exchange Fragmentation (`FIN-SRC-038`):** Price discovery for XLM and major stablecoins (USDC) occurs primarily on large off-chain CEXs; Stellar DEX often **lags** CEX price discovery, creating arbitrage flows and adverse selection for stale resting SDEX/AMM quotes.
- `[ENG]` **Dual-Source Price Rule:** Never trust an isolated thin Stellar SDEX pair price as "fair value" without cross-checking an independent reference feed (major CEX/oracle aggregate) and computing net executable depth.

---

## 2. Domain B — Fundamental Analysis (Asset Economics, Tokenomics & Macro)

### 2.1 Valuation, Supply/Demand & Token Economics
- `[THY]` **Token Utility Valuation (`FIN-SRC-040`):** Unlike equities backed by legally enforceable cash-flow claims (dividends/buybacks/liquidation rights), pure utility/network tokens derive fundamental value from **transaction/settlement demand, fee capture, staking/security demand, and net issuance/burn schedule**.
- `[EST]` **Crypto Factor Structure (`FIN-SRC-022`):** Cross-sectional crypto returns load primarily on **crypto market, size, and momentum**, plus select network-activity/adoption metrics. Classical equity accounting ratios (P/E, P/B) **do not transfer** to most tokens.
- `[EMP]` **Sentiment & Speculative Mispricing (`FIN-SRC-009`):** High investor sentiment disproportionately inflates hard-to-value, young, unprofitable, volatile, small-cap assets — followed by negative expected excess returns as sentiment mean-reverts.
- `[ENG]` **Stellar Asset Fundamental Checklist:** For any non-native Stellar asset (`ASSET:ISSUER`), fundamental safety evaluation **must** check:
  1. **Issuer Trust & Authorization Flags (`FIN-SRC-039`):** `AUTH_REQUIRED`, `AUTH_REVOCABLE`, `AUTH_CLAWBACK_ENABLED`, issuer lock status (master key weight = 0 vs mutable minting authority).
  2. **Supply Concentration & Mint/Burn Risk:** Top-holder concentration, unlimited vs capped supply, treasury/vesting overhang.
  3. **Reserve Backing & Anchor Credibility (for Stablecoins/RWAs):** Audited fiat reserves (e.g., USDC) vs opaque/unbacked issuer claims.
  4. **Real On-Chain Activity vs Wash Activity:** Active non-self-trading accounts, payment volume, unique trustlines, fee burn.

---

## 3. Domain C — Technical Analysis (Evidence vs Chart-Pattern Folklore)

### 3.1 Separating Empirically Validated Signals from Noise
| Concept | Epistemic Tag | Evidence Summary & Operational Rule |
|---|---|---|
| **Time-Series Momentum (TSMOM)** | `[EST]` | Volatility-scaled own-asset trend (`FIN-SRC-019`) persists across multi-week/month horizons in equities, FX, commodities, and crypto (`FIN-SRC-022`). *Caveat:* Sharp reversal/crash risk when regimes snap. |
| **Cross-Sectional Momentum** | `[EST]` | Relative strength winners vs losers (`FIN-SRC-018`, `FIN-SRC-022`) supported empirically; sensitive to transaction costs on high-turnover rebalancing. |
| **Volatility Breakouts & Contraction** | `[EMP]` | Low-vol compression predicts heightened breakout *magnitude* (not direction), consistent with GARCH/HAR clustering (`FIN-SRC-023`, `FIN-SRC-024`). |
| **Volume-Price Confirmation** | `[EMP]` | Price moves accompanied by abnormally low liquidity/depth carry high reversal/manipulation risk (`FIN-SRC-010`, `FIN-SRC-014`). |
| **Classical Chart Patterns (H&S, Triangles, Fibonacci, Elliott Wave)** | `[HYP / NEG]` | `FIN-SRC-020` shows weak conditional distribution shifts; `FIN-SRC-021` proves data-snooped rule mining fails OOS net of costs. **Never use subjective chart patterns as standalone live trade triggers.** |
| **Collinear Oscillator Stacking (RSI + Stoch + MACD + CCI)** | `[NEG]` | Multiple lagged transformations of the same price series create **illusion of independent confirmation** (violates `MECH-005` independence). Use at most one trend proxy + one vol/liquidity proxy. |

---

## 4. Domain D — Portfolio Construction, Risk Management & Survival

### 4.1 Estimation Error, Diversification & Portfolio Construction
- `[EST]` **Mean-Variance Fragility (`FIN-SRC-025`, `FIN-SRC-026`, `FIN-SRC-031`):** Errors in expected return **means** are ~10× more destructive than variance errors and ~20× more destructive than covariance errors. Unregularized Markowitz acts as an "error maximizer" and routinely loses OOS to naive **$1/N$**.
- `[EST]` **Covariance Shrinkage (`FIN-SRC-027`):** Ledoit-Wolf shrinkage guarantees well-conditioned, invertible covariance matrices when sample size $T$ is short relative to asset count $N$.
- `[EST/EMP]` **Hierarchical Risk Parity (`FIN-SRC-028`):** HRP avoids matrix inversion altogether via hierarchical clustering and recursive bisection, reducing out-of-sample variance and tail concentration.
- `[ENG]` **Mandatory Baselines:** Every VESPER portfolio allocator must beat **100% Hold Cash (XLM/USDC)** (on risk-adjusted drawdown) and **$1/N$ / Volatility-Weighted naive baseline** out-of-sample net of costs before promotion.

### 4.2 Tail Risk, Coherent Risk Measures & Survival Sizing
- `[THY/EST]` **Expected Shortfall (ES / CVaR) > VaR (`FIN-SRC-005`, `FIN-SRC-029`):** VaR ignores loss severity beyond the quantile and violates subadditivity (can penalize diversification). **CVaR / ES** is coherent, convex, and directly captures extreme tail loss.
- `[THY/EST]` **Fractional Kelly & Risk of Ruin (`FIN-SRC-030`):** Full Kelly maximizes asymptotic log-wealth *only* under exact known probabilities. Under noisy estimation, full Kelly produces unacceptable drawdowns (e.g., >50% drawdown probabilities) and ruin risk. **VESPER strictly caps sizing at fractional Kelly ($c \in [0.10, 0.25]$), further bounded by CVaR, liquidity % depth, and hard max-drawdown limits.**
- `[EST]` **Backtest Overfitting Guards (`FIN-SRC-007`, `FIN-SRC-008`, `FIN-SRC-032`, `FIN-SRC-043`):** Any strategy or parameter selected from $N > 1$ trials **must** pass:
  - **Deflated Sharpe Ratio (DSR)** adjusting for skewness, kurtosis, $T$, and $N$.
  - **Probability of Backtest Overfitting (PBO)** via Combinatorially Symmetric Cross-Validation (CSCV).
  - **Purged & Embargoed K-Fold CV** (`FIN-SRC-001`) when trade labels overlap in time.

### 4.3 Financial ML Realism
- `[EST]` **Tabular Data Dominance of Regularized Trees (`FIN-SRC-041`, `FIN-SRC-044`):** On low-SNR, noisy financial tabular features, regularized linear models (`Ridge`/`ENet`) and gradient-boosted trees (`LightGBM`/`XGBoost`) reliably outperform deep neural architectures.
- `[EST]` **Fractional Differentiation (`FIN-SRC-001`):** Integer differencing ($\Delta P$) achieves stationarity but destroys long-memory price information; fractional differentiation ($d \in (0, 1)$) preserves maximum predictive memory while passing ADF stationarity tests.

---

## 5. Domain E — Execution Intelligence (Costs, Impact, Adverse Selection & Stellar)

### 5.1 Execution Cost Decomposition
Total realized implementation shortfall for order size $Q$ equals:
$$\text{Total Cost} = \text{Half-Spread} + \text{Exchange/Pool Fee} + \text{Network Fee} + \text{Temporary \& Permanent Impact} + \text{Adverse Selection / Timing Risk} + \text{Failed-Tx Cost}$$

- `[THY/EST]` **Optimal Scheduling (`FIN-SRC-016`):** Splitting large orders over time reduces temporary market impact at the cost of higher volatility/timing risk (Almgren-Chriss trade-off).
- `[THY]` **Passive vs Aggressive Orders (`FIN-SRC-017`):** Passive limit orders earn the spread and avoid taker fees, **but** suffer **adverse selection** (fills happen disproportionately right before the price moves against you) and non-fill opportunity cost.
- `[THY/EST]` **AMM Slippage & LVR (`FIN-SRC-036`, `FIN-SRC-037`):** For constant-product pool $(x, y)$ with fee $\phi$ (Stellar CAP-38: $\phi = 0.003$), swapping $\Delta x$ yields:
  $$\Delta y = \frac{y \cdot (1-\phi)\Delta x}{x + (1-\phi)\Delta x}$$
  Passive LP positions systematically lose **Loss-Versus-Rebalancing (LVR $\propto \sigma^2/8$)** to informed arbitrageurs whenever external prices move. VESPER must **never** LP volatile pairs blindly assuming fee APR = profit.

### 5.2 Stellar Mainnet Execution Realities (`FIN-SRC-039`)
- **Base Reserve & Minimum Balances:** Every account requires base XLM reserve plus incremental reserves per trustline, open offer, and pool share — capital locked in reserves is **not** freely deployable liquidity.
- **Ledger Close Cadence (~5 seconds) & Surge Pricing:** Transaction inclusion is discrete per ledger; during congestion, Dutch/bid fee auctions raise effective `stroop` fees.
- **Atomic Path Payments (`strictSend` / `strictReceive`):** Native multi-hop routing across SDEX order books and AMM pools executes **atomically** (either full fill within slippage bound or clean revert — eliminating partial multi-leg leg-risk!).
- **Transaction Failure Risk:** Failed transactions still consume network fees and can miss time-sensitive exits; enforce simulation (`Horizon`/`Soroban RPC`) and dynamic slippage bounds prior to signing.

---

## 6. Traditional Equity vs Crypto vs Stellar Transferability Matrix

| Research Finding / Mechanism | Traditional Equities | Major CEX Crypto (BTC/ETH) | Stellar Mainnet (XLM/USDC/SDEX/AMM) |
|---|---|---|---|
| **Spread & Kyle's $\lambda$ impact** | Valid | Valid | Valid (even more nonlinear on thin pairs) |
| **GARCH / HAR-RV volatility clustering** | Valid | Valid | Valid (fat-tailed jumps stronger) |
| **Time-series momentum** | Valid | Valid | Adapted (high crash/reversal risk on thin tokens) |
| **DCF / P/E / P/B fundamental valuation** | Valid | Mostly Invalid | Invalid (use issuer/reserve/on-chain metrics) |
| **Investor Sentiment (`Baker-Wurgler`)** | Valid | Adapted | Valid conceptually (extreme on micro-cap tokens) |
| **Ledoit-Wolf Shrinkage / HRP / CVaR** | Valid | Valid | Valid (essential due to small $N$ and tail spikes) |
| **DSR / PBO / Purged CV** | Valid | Valid | Valid (mandatory given short clean histories) |
| **AMM Constant-Product Slippage / LVR** | N/A | DeFi-only | **Directly Applicable** (CAP-38 pools) |
| **24/7 Trading / No Closing Bell** | Breaks equity calendar | Valid | Valid (no overnight gap, continuous funding/vol) |