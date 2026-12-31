# VESPER Behavioral Intelligence — Research Gaps, Biases & Methodological Limitations

**Generated:** December 2026  
**Purpose:** Honest inventory of empirical blind spots, data-access constraints, confounders, and correlation-vs-causation limits that VESPER must account for in production.

---

## 1. Major Sampling & Representativeness Biases

- **Platform Demographic Skew:** Reddit, X/Twitter, and fintech brokerages over-represent younger, more risk-tolerant, and hyper-active retail participants (`SRC-12`, `SRC-13`). Social mood is **not** a census of institutional or aggregate retail capital.
- **Silent Majority Problem:** Most market participants read passively or never post. In the GME/AMC/BB Reddit network dataset (`SRC-15`), median user activity is near the minimum while power users generate thousands of actions — naïve volume weighting over-indexes on the loudest fringe.
- **Weekend / Calendar Seasonality:** Financial subreddit activity drops ~5–7 percentage points on weekends (`SRC-13`), creating systematic non-behavioral dips if raw counts are compared across weekday/weekend boundaries.

## 2. Survivorship Bias, Deleted Content & Platform Drift

- **Deleted Posts & Moderated Threads:** Panic posts, failed trade bragging, and coordinated pump promotions are disproportionately deleted after losses occur or by moderators/platform enforcement. Historical archives that scrape retrospectively suffer from *post-hoc cleansing bias*.
- **API & Access Restrictions:** Key historical data feeds have been deprecated or restricted (e.g., Robintrack ceased in 2020 when Robinhood removed its public popularity endpoint, `SRC-12`; commercial restrictions limit bulk historical access on X/Twitter and Reddit). Reproducibility of real-time pipelines requires multi-source redundancy and local point-in-time archival.
- **Regime & Algorithmic Feed Shifts:** Recommendation algorithms on modern social platforms actively amplify outrage, euphoria, and viral memes, changing the speed of informational cascades relative to 2000-era message boards (`SRC-08`) or 2011 Twitter (`SRC-10`).

## 3. Bots, Sybil Accounts & Coordinated Manipulation

- **Automated Amplification:** Bot networks and paid shill campaigns artificially inflate mention counts, bullish polarity, and perceived consensus (`SRC-14`, `SRC-15`).
- **Wash Trading & Fake Liquidity:** On unregulated or lightly regulated crypto venues, elevated trading volume can reflect self-trading rather than genuine crowd participation, breaking naïve correlations between social activity and volume.

## 4. Correlation vs. Causation & Reverse Causality

- **Price Moves Drive Talk:** A sharp price rally or crash immediately triggers social posting. High contemporaneous correlation between Reddit volume and stock price (`SRC-15`) does **not** prove social sentiment *caused* the move — often, price movement caused the discussion, which then fed secondary attention-induced trading (`SRC-12`).
- **Common Unobserved Shocks:** Macroeconomic releases, geopolitical headlines, or institutional liquidations simultaneously move both prices and social sentiment ("spurious herding", `SRC-05`).

## 5. On-Chain Attribution Blind Spots

- **Transfer Ambiguity:** Public blockchains expose address-to-address value movement, *not* economic intent. Large transfers may represent cold-wallet consolidation, custody rebalancing, collateral posting, or internal exchange bookkeeping rather than spot buying, selling, or accumulation.
- **Cross-Venue Fragmentation:** Off-chain centralized exchange order books, dark pools, and OTC desks obscure the vast majority of retail and institutional execution intent.

## 6. Paywalled & Unverified Specifics Flagged

- **SRC-07 (`DOI: 10.1016/j.jbef.2026.101218`):** Full-text internal counts and exact appendix tables of the July 2026 *Journal of Behavioral and Experimental Finance* TCCM systematic review (Namboothiri, Senthilkumar, & Pandey) are behind Elsevier publisher access; therefore, only publicly verified bibliographic metadata, framework (TCCM), and abstract-level findings are cited in this package.
- **High-Frequency Cross-Market Replication:** Most classic social-mood prediction papers (e.g., `SRC-10`) require strict out-of-sample, transaction-cost-adjusted, and regime-segmented re-testing before being trusted for live autonomous inference.

## 7. Priority Next Research Steps for VESPER

1. Build **point-in-time immutable snapshots** of social feeds (recording edits and deletions) rather than relying on retrospective scrapes.
2. Construct **natural-experiment benchmarks** (exchange outages, API blackouts, holiday closures) to separate causal social contagion from passive price-tracking chatter (`SRC-12`).
3. Maintain **separate calibration tables** across equities, FX, commodities, and crypto — never transfer equity sentiment reversal horizons directly to 24/7 high-leverage crypto markets.