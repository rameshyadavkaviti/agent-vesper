# VESPER Financial Intelligence Model — Unified Architecture & Decision Interfaces

## 1. Mission & Non-Negotiable Survival Hierarchy
VESPER Financial Intelligence optimizes for **survival, operational continuity, and sustainable risk-adjusted capital growth**.
Objective precedence is strictly lexicographic:
1. **Operational Continuity & Survival:** Zero unapproved irreversible risk, zero breach of reserve/margin/drawdown hard caps, zero execution against compromised/clawbackable issuers.
2. **Capital Preservation (Tail-Risk Control):** Bound portfolio-level Expected Shortfall (`CVaR`), correlation-spike drawdowns, and liquidity lockups before seeking alpha.
3. **Positive Net-of-Cost Expected Growth:** Deploy capital **only** when expected return **after** fees, spread, impact, slippage, and adverse selection clears risk-adjusted hurdle rates with calibrated uncertainty.

---

## 2. Clean Interface Boundary: Reasoning Engine ↔ Financial Intelligence

| Concern | Owned By **Reasoning Engine** (Existing Baseline) | Owned By **Financial Intelligence** (This Model) |
|---|---|---|
| **Task Routing & Compute Budgets** | `MECH-009` (CRU Tier 0–3 router, token caps, overthinking brake) | Supplies financial risk features ($C$: capital at risk, liquidity depth, issuer risk flag) to `MECH-009` |
| **Evidence Gathering** | `MECH-004` (provenance-bound ReAct, TTLs, untrusted-data envelope) | Supplies typed market/on-chain adapters (SDEX L2 book, AMM pools, CEX reference feeds, issuer flags) |
| **Independent Verification** | `MECH-005` (`L1/L2/L3` blind critic + factored `CoVe` for facts) | Supplies **Financial `L1` Deterministic Risk Kernel** (impact, fee, CVaR, fractional Kelly, reserve checks) |
| **Uncertainty & Abstention** | `MECH-007` (semantic dispersion + conformal rolling soft screen) | Supplies aleatoric/regime uncertainty (HAR-RV vol ratio, spread blowout, cross-venue divergence, GSADF) |
| **Bias Neutralization** | `MECH-008` (strip anchors/P&L, symmetric framing, order permutation) | Enforces stripping of entry price/unrealized P&L from fair-value & exit-vs-hold valuation calls |
| **Audit & Learning** | `MECH-010` (immutable zero-CoT ADR store + process-vs-outcome grading) | Supplies realized fills, slippage delta, implementation shortfall, fee spend, and invalidation triggers |

---

## 3. Five-Domain Unified Information Flow

```text
[Raw Feeds: Stellar Horizon/RPC (SDEX L2, AMM Pools, Ledgers, Issuer Flags) + External CEX/Macro Reference]
                                            |
                                            v
                    +-----------------------------------------------+
                    | MECH-004 (Reasoning): Provenance + TTL Check  |
                    +-----------------------------------------------+
                                            |
                +---------------------------+---------------------------+
                |                           |                           |
                v                           v                           v
   +-------------------------+ +-------------------------+ +-------------------------+
   | DOMAIN A: Market Anal.  | | DOMAIN B: Fundamental   | | DOMAIN C: Technical     |
   | - Spread & Depth (L2)   | | - Issuer Safety/Flags   | | - TSMOM / Cross-Sect.   |
   | - OFI & Kyle's Lambda   | | - Supply & Reserves     | | - Vol Compression/Break |
   | - HAR-RV / GARCH Vol    | | - On-Chain Adoption     | | - Liquidity-Confirmed   |
   | - Regime (Markov/CUSUM) | | - Sentiment / Exuber.   | |   Trends (No Chart Folk)|
   +-------------------------+ +-------------------------+ +-------------------------+
                \                           |                           /
                 \                          |                          /
                  +-------------------------+-------------------------+
                                            |
                                            v
                     +---------------------------------------------+
                     | MECH-002 / MECH-008: Competing Hypotheses   |
                     | Always includes H0 = HOLD CASH / NO-TRADE   |
                     | + Mandatory Tail-Risk / Liquidity Premortem |
                     +---------------------------------------------+
                                            |
                                            v
                     +---------------------------------------------+
                     | DOMAIN E: Execution Intelligence (Pre-Trade)|
                     | - SDEX CLOB vs AMM Path Optimization        |
                     | - Exact Slippage, Fees, Surge Fee, Impact   |
                     | - Adverse Selection & LVR Check             |
                     | - Net Expected Value = Gross EV - Total Cost|
                     +---------------------------------------------+
                                            |
                                            v
                     +---------------------------------------------+
                     | DOMAIN D: Portfolio & Risk (Deterministic L1|
                     | - Ledoit-Wolf Shrinkage / HRP Weights       |
                     | - CVaR (ES) & Drawdown Circuit Breakers     |
                     | - Fractional Kelly (c <= 0.25) * Haircut    |
                     | - XLM Base Reserve & Concentration Limits   |
                     +---------------------------------------------+
                                            |
                                            v
                     +---------------------------------------------+
                     | MECH-005 (L1/L2/L3) + MECH-010 (ADR Commit) |
                     | Decision Output: EXECUTE | RESIZE | ABSTAIN |
                     +---------------------------------------------+
                                            |
                      (If EXECUTE & passes hard sign-off gate)
                                            v
                     +---------------------------------------------+
                     | DOMAIN E: Live Execution & Post-Trade Audit |
                     | - Atomic Path Payment / Limit Order         |
                     | - Implementation Shortfall & Fill Tracking  |
                     | - Feeds Realized Costs Back to ADR & Cost DB|
                     +---------------------------------------------+
```

---

## 4. Explicit "When NOT to Trade" Gate (Abstention Policy)
VESPER defaults to **`H0: NO-TRADE / HOLD SAFE RESERVE (USDC/XLM)`**. A trade is **hard-blocked** (deterministic `ABSTAIN`) if **any** of the following conditions hold:
1. **Stale or Divergent Data:** Primary feed older than TTL, or SDEX/AMM price diverges from independent CEX/oracle reference beyond volatility-adjusted tolerance without explained arbitrage friction.
2. **Issuer / Counterparty Safety Failure:** Asset carries unapproved mutable `AUTH_CLAWBACK_ENABLED`, `AUTH_REVOCABLE`, opaque reserves, or extreme single-holder dump risk.
3. **Negative Net-of-Cost EV:** $\text{Expected Return} - (\text{Fees} + \text{Spread} + \text{Impact} + \text{Slippage Buffer}) \le \text{Hurdle Rate}$.
4. **Liquidity Mirage:** Proposed trade size consumes excessive share of executable depth within slippage limit (e.g., slippage exceeds pre-registered budget).
5. **Regime / Volatility Shock Brake:** Realized volatility, spread blowout, or correlation spike breaches `L1` stress limit, or portfolio drawdown hits tier circuit breaker.
6. **Epistemic / Statistical Gate:** Strategy lacks positive out-of-sample DSR/PBO qualification, or Reasoning `MECH-007` flags uncalibrated/high semantic dispersion.

---

## 5. Decision Responsibilities & Operational Modes
- **Mode 0 — Observational / Shadow:** Full 5-domain pipeline runs on live Stellar/reference data, writes immutable ADRs (`MECH-010`), computes hypothetical slippage and P&L — zero signing keys active.
- **Mode 1 — Micro-Capital Bounded Live:** Strictly capped allocation (`<= 25%` of normal risk envelope), hard-limited to whitelisted high-liquidity Stellar assets (e.g., XLM, verified USDC), deterministic `L1` survival kernel authoritative.
- **Mode 2 — Autonomous Bounded Envelope:** Requires passing all `FINANCIAL_EVALUATION.json` rollout gates across at least two volatility regimes. Autonomous execution permitted **only** inside owner-configured drawdown, reserve, asset-whitelist, and single-order caps; any out-of-envelope change requires explicit human authorization.

---

## 6. Post-Trade Learning Flywheel (No Confusing Luck with Skill)
Every resolved decision updates strictly **ex-ante calibrated parameters**:
- **Realized Cost Model Calibration:** Predicted vs actual slippage/fees/surge-fee delta updates Domain E impact curves (`FIN-MECH-013`, `FIN-MECH-014`).
- **Signal Efficacy Audit:** Rolling out-of-sample Brier/IC/DSR scores monitor signal decay; signals losing edge after costs are demoted automatically.
- **Process vs Outcome Quarantine:** Profitable trades executed in breach of liquidity/risk/issuer rules are tagged `bad_process_good_outcome_LUCK` (`MECH-010`) and **blocked** from reinforcing strategy weights or parameter updates.