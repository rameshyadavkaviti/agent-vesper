# VESPER Behavioral Intelligence — Knowledge Base

**Version:** 1.0  
**Generated:** December 2026  
**Purpose:** Scientific and empirical foundation for VESPER's Behavioral Intelligence cognitive capability — modeling, detecting, and contextualizing collective human market behavior without conflating expressed social sentiment with executed order flow or on-chain transfer intent.

---

## 1. Epistemic Taxonomy

Every statement in this knowledge base is classified into one of four evidence tiers:
1. **[EMPIRICAL]** — Supported by peer-reviewed observational or experimental market data with documented datasets and statistics.
2. **[THEORETICAL]** — Derived from formal economic, psychological, or game-theoretic models (e.g., noise trader risk, informational cascades).
3. **[HYPOTHESIS]** — Plausible mechanism consistent with empirical patterns but lacking clean causal identification across regimes.
4. **[ENGINEERING]** — Actionable design guidance for VESPER's ingestion, signal fusion, and false-positive mitigation pipelines.

---

## 2. Core Theoretical & Empirical Foundations

### 2.1 The Two Pillars of Behavioral Finance
- **[THEORETICAL]** Per Barberis & Thaler (2003) (`SRC-04`) and Shleifer (2000) (`SRC-01`), persistent mispricing requires both **(a) investor psychology** (non-fully-rational beliefs and preferences) and **(b) limits to arbitrage** (costs, short-sale constraints, horizon risk, and noise trader risk preventing rational capital from immediately correcting prices).
- **[EMPIRICAL]** Baker & Wurgler (2007) (`SRC-06`) operationalize this through the **top-down Sentiment Seesaw**: assets that are difficult to value and difficult to arbitrage (newer, smaller, more volatile, distressed, or speculative assets) exhibit the strongest sensitivity to aggregate investor sentiment swings, whereas bond-like assets (e.g., regulated utilities) are least affected.

### 2.2 Noise Trader Risk & Positive Feedback Trading
- **[THEORETICAL]** Noise traders acting on sentiment rather than fundamentals create *noise trader risk* — the risk that mispricing deepens in the short term before correcting (`SRC-01`, `SRC-06`). Rational arbitrageurs with short horizons cannot safely bet against extreme sentiment.
- **[THEORETICAL / EMPIRICAL]** Positive feedback trading (buying after price increases, selling after drops) amplifies trends and prolongs bubbles, as seen in speculative equity episodes and high-attention retail surges (`SRC-01`, `SRC-12`).

---

## 3. Collective Behavioral Phenomena & Real-World Evidence

### 3.1 Fear, Panic Selling, FOMO, Greed, Euphoria & Capitulation
- **Search-Based Fear & Reversals [EMPIRICAL]:** Da, Engelberg & Gao (2015) (`SRC-11`) show that surges in negative economic search queries (FEARS) correlate with contemporaneous negative returns and elevated volatility, followed by short-term return reversals consistent with temporary panic selling rather than permanent fundamental repricing.
- **Media Pessimism & Volume Spikes [EMPIRICAL]:** Tetlock (2007) (`SRC-09`) finds that high media pessimism predicts downward price pressure followed by reversion, while both extreme pessimism and extreme optimism predict unusually high trading volume.
- **Attention-Driven Euphoria / FOMO [EMPIRICAL]:** Barber, Huang, Odean & Schwarz (2022) (`SRC-12`) document that stocks experiencing extreme daily buying surges by Robinhood users averaged **+14% abnormal return on the herding day** (much of it at the open, +11%) and **-4.7% 20-day abnormal returns** afterward (up to ~-5% to -9% over the next month in extreme episodes). Even when retail traders aggressively bought sharp price *drops* ("buying the dip"), subsequent returns remained negative, suggesting retail attention slowed price discovery to negative news.

### 3.2 Herding, Informational Cascades & Crowd Psychology
- **Taxonomy of Herding Mechanisms [THEORETICAL]:** Hirshleifer & Teoh (2003) (`SRC-05`) distinguish:
  1. *Informational cascades* — agents ignore private signals and imitate prior observable actions.
  2. *Reputational herding* — managers/analysts mimic consensus to protect career outcomes.
  3. *Payoff externalities* — utility depends directly on others' actions (e.g., bank runs, liquidity crunches, short squeezes).
  4. *Social learning* — updating beliefs rationally or semi-rationally from peers' visible behavior.
- **Self-Reinforcing Herding Persistence [EMPIRICAL]:** A stock heavily bought by Robinhood investors on day $t$ is **10% more likely** to experience another herding episode on day $t+1$ (`SRC-12`), reflecting feedback loops between price movement, app "Top Mover" lists, media coverage, and social discussion.
- **Crisis-Regime Herding & Adaptive AI Context [EMPIRICAL / REVIEW]:** The 2026 TCCM systematic review (`SRC-07`) highlights that herding intensifies during periods of high volatility, low returns, and economic uncertainty, and emphasizes modern machine learning models combining market sentiment, news sentiment, and investor mood to capture non-static adaptive herding.

### 3.3 Biases: Overconfidence, Overreaction, Confirmation Bias & Loss Aversion
- **Disposition Effect & Loss Aversion [EMPIRICAL]:** Investors exhibit a documented tendency to realize gains quickly while holding losing positions for extended periods (`SRC-02`, `SRC-03`, `SRC-04`).
- **Disagreement vs. Directional Consensus [EMPIRICAL]:** Antweiler & Frank (2004) (`SRC-08`) analyzed >1.5M stock message-board posts and established a critical nuance for VESPER: **disagreement among participants strongly predicts elevated trading volume**, even when directional sentiment alone yields economically small return predictability.

### 3.4 Narrative Formation, Propagation & Sudden Sentiment Shifts
- **Multimodal & Social Amplification [EMPIRICAL]:** Financial subreddits propagate narratives via both text and images/memes (`SRC-16`). During the 2020–2021 meme-stock episodes (`SRC-15`), discussion activity on r/WallStreetBets rose abruptly in tandem with price spikes (GME peak week Jan 25–31, 2021; AMC second peak early June 2021).
- **Heavy-Tailed User Participation [EMPIRICAL]:** In the GME/AMC/BB Reddit network dataset (`SRC-15`), user activity ranges from 1 action to thousands, with medians near the minimum — meaning **narrative volume is heavily skewed by a small core of hyper-active posters** (potential influencers, power users, or automated accounts).

---

## 4. Sentiment vs. Market Behavior vs. On-Chain Evidence

A central architectural rule of VESPER is **never equating expressed sentiment with executed capital flow, or raw blockchain transfers with buying/selling/accumulation**.

| Signal Layer | What It Directly Measures | What It Does **NOT** Prove | Key Failure Mode |
|---|---|---|---|
| **Social / Forum Sentiment** (Reddit, X, StockTwits) | Publicly expressed language, image memes, attention, disagreement | Actual trade execution, position sizing, or net capital flow | Silent majority bias, bots, performative posting, karma farming (`SRC-13`, `SRC-15`) |
| **Search / Attention Proxies** (Google Trends, Top Movers) | Information-seeking intensity and salience | Directional conviction (bullish vs. bearish) | High attention precedes both euphoria peaks and crash reversals (`SRC-11`, `SRC-12`) |
| **Market Microstructure** (Volume, Volatility, Spreads, Price) | Executed transactions, liquidity provision, risk repricing | Underlying motive (hedging vs. speculation vs. liquidation vs. wash trading) | Coordinated pump-and-dumps manufacture fake volume and price momentum (`SRC-14`) |
| **On-Chain Transfers** | Cryptographic state transitions between addresses/contracts | Whether a transfer is a buy, sell, OTC settlement, wallet migration, or exchange reshuffle | Mislabeling internal exchange consolidation or custody moves as "whale accumulation" |

---

## 5. Manipulation, Coordinated Activity & Early Warning Signals

- **Coordinated Pump-and-Dump Forensics [EMPIRICAL]:** Xu & Livshits (2019) (`SRC-14`) documented the anatomy of cryptocurrency pump-and-dump schemes coordinated on messaging platforms, characterized by:
  1. Selection of low-liquidity assets vulnerable to sharp price impact.
  2. Pre-pump accumulation by organizers prior to public announcement.
  3. Sudden synchronized burst of social/messaging promotion and buy volume.
  4. Rapid post-peak dump into retail FOMO demand.
- **Temporal & Calendar Confounders [EMPIRICAL]:** Reddit financial posting drops by **5–7 percentage points on weekends** relative to weekdays (`SRC-13`), creating false "sentiment cooling" signals unless normalized by day-of-week and time-of-day baselines.

---

## 6. VESPER Behavioral Intelligence Architecture Principles

1. **[ENGINEERING] Decoupled Multi-Layer Signal Model:** Store and score four separate tensors per asset-time bucket: `Attention_Intensity`, `Expressed_Polarity`, `Disagreement_Dispersion`, and `Coordination_Anomaly_Score`. Never collapse them into a single "sentiment score."
2. **[ENGINEERING] Temporal Lead-Lag Alignment:** Align social timestamps (UTC), market bars (open/close/intraday), and on-chain block times explicitly to separate *reactive* chatter (posting after a candle moves) from *leading* divergence (sentiment/coordination rising before abnormal volume).
3. **[ENGINEERING] Regime Conditioning:** Apply different sensitivity thresholds during low-volatility expansion vs. high-volatility crisis/liquidation regimes (`SRC-06`, `SRC-07`). Hard-to-value, low-liquidity assets receive a higher **Sentiment Sensitivity Multiplier**.
4. **[ENGINEERING] Anti-Confusion Gate for On-Chain Data:** Require independent corroboration (entity-labeled venue type, order-book flow, or derivatives funding/open interest) before mapping any on-chain transfer to behavioral intent such as "panic exit" or "accumulation."
5. **[ENGINEERING] Source-Bias Normalization:** Always weight social signals by author-activity concentration (penalizing heavy-tailed spam bursts), account-age/bot-likelihood scores, and weekday/weekend baselines (`SRC-13`, `SRC-15`).