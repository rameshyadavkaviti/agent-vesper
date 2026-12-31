# VESPER Behavioral Intelligence — Verified Source Catalog

**Last Verified:** December 2026  
**Scope:** Foundational behavioral finance literature, empirical market-behavior studies, systematic reviews, central bank working papers, market-manipulation forensics, and public longitudinal social-media datasets.

> **Verification Policy:** Only sources confirmed via bibliographic metadata, DOI/RePEc/NBER/arXiv/publisher records are included with exact identifiers. Unverified secondary claims are excluded.

---

## 1. Requested Foundational Bibliography (All 7 Confirmed)

| ID | Citation | Publisher / Venue | Identifiers | Core Contribution to VESPER |
|---|---|---|---|---|
| **SRC-01** | Shleifer, A. (2000). *Inefficient Markets: An Introduction to Behavioral Finance*. Clarendon Lectures in Economics. | Oxford University Press (224 pp.) | ISBN-13: `978-0-19-829227-2` / ISBN-10: `0198292279` | Noise trader risk, limits to arbitrage, closed-end fund puzzle, positive feedback investment strategies, and a foundational model of investor sentiment. |
| **SRC-02** | Bruce, B. (Ed.). (2010). *Handbook of Behavioral Finance*. | Edward Elgar Publishing (435 pp.) | ISBN-13: `978-1-84844-651-9` (print) / `978-0-85793-091-0` (e-book) | Three-part synthesis: (1) Behavioral Biases (herding, information processing, disposition effect), (2) Behavior in the Investment Process (transaction costs, sentiment, overconfidence, forecasts), (3) Global Behavior (Malaysia, Finland, Australia, Brazil). |
| **SRC-03** | Thaler, R. H. (2015). *Misbehaving: The Making of Behavioral Economics*. | W. W. Norton & Company (415–432 pp.) | ISBN-13: `978-0-393-08094-0` / ISBN-10: `0393080943` | Historical and empirical narrative of anomalies violating expected utility and EMH: mental accounting, endowment effect, fairness, loss aversion, and market overreaction. |
| **SRC-04** | Barberis, N., & Thaler, R. (2003). "A Survey of Behavioral Finance." In G. M. Constantinides, M. Harris, & R. M. Stulz (Eds.), *Handbook of the Economics of Finance*, Vol. 1B, Ch. 18, pp. 1053–1128. | Elsevier (also NBER Working Paper 9222, Sept 2002) | DOI: `10.3386/w9222` (NBER); RePEc: `eee:finchp:2-18` | Canonical two-pillar framework: **limits to arbitrage** and **investor psychology**. Covers aggregate stock market, cross-section of returns, individual trading behavior, and corporate finance. |
| **SRC-05** | Hirshleifer, D., & Teoh, S. H. (2003). "Herd Behaviour and Cascading in Capital Markets: A Review and Synthesis." *European Financial Management*, 9(1), 25–66. | Wiley / EFMA | DOI: `10.1111/1468-036X.00207`; RePEc: `bla:eufman:v:9:y:2003:i:1:p:25-66` | Synthesizes payoff/reputational externalities, social learning, and informational cascades; analyzes incentives to herd, cascade, protect against herding, or exploit others' herding. |
| **SRC-06** | Baker, M., & Wurgler, J. (2007). "Investor Sentiment in the Stock Market." *Journal of Economic Perspectives*, 21(2), 129–152. | American Economic Association (also NBER WP 13189) | DOI: `10.1257/jep.21.2.129`; RePEc: `aea:jecper:v:21:y:2007:i:2:p:129-152` | Top-down macroeconomic approach defining sentiment as beliefs about future cash flows/risks unjustified by facts; introduces composite sentiment index and the **Sentiment Seesaw** (hard-to-value, hard-to-arbitrage stocks are most sensitive). |
| **SRC-07** | Namboothiri, D. S., Senthilkumar, A., & Pandey, N. (2026). "Investor Herding Behavior: A Systematic Literature Review and Future Research Agenda with TCCM Framework." *Journal of Behavioral and Experimental Finance*, 51, 101218 (July 2026). | Elsevier | DOI: `10.1016/j.jbef.2026.101218`; RePEc: `eee:beexfi:v:51:y:2026:i:c:s2214635026000808`; Corpus ID: `290225311` | Systematic literature review using the Theory-Context-Characteristics-Methodology (TCCM) framework covering modern empirical herding literature (including machine learning approaches, emerging markets, and news/economic uncertainty sentiment). |

---

## 2. Core Empirical Studies: Social Media, Attention, Sentiment & Trading

| ID | Citation | Venue / Repository | Verified Empirical Finding |
|---|---|---|---|
| **SRC-08** | Antweiler, W., & Frank, M. Z. (2004). "Is All That Talk Just Noise? The Information Content of Internet Stock Message Boards." *Journal of Finance*, 59(3), 1259–1294. | *Journal of Finance* | Analyzed >1.5M messages on Yahoo! Finance and Raging Bull. Message volume/sentiment had statistically significant but economically small return effects; **disagreement predicted higher trading volume**, and message activity predicted volatility. |
| **SRC-09** | Tetlock, P. C. (2007). "Giving Content to Investor Sentiment: The Role of Media in the Stock Market." *Journal of Finance*, 62(3), 1139–1168. | *Journal of Finance* | High pessimism in *Wall Street Journal* "Abreast of the Market" columns induced downward pressure on market prices followed by reversion; unusually high or low pessimism predicted elevated trading volume. |
| **SRC-10** | Bollen, J., Mao, H., & Zeng, X. (2011). "Twitter Mood Predicts the Stock Market." *Journal of Computational Science*, 2(1), 1–8. | Elsevier | Demonstrated that aggregate mood dimensions extracted from public tweets exhibited predictive correlation with short-term changes in the Dow Jones Industrial Average (subject to later replication scrutiny regarding sampling and regime stability). |
| **SRC-11** | Da, Z., Engelberg, J., & Gao, P. (2015). "The Sum of All FEARS: Investor Sentiment and Asset Prices." *Review of Financial Studies*, 28(1), 1–32. | Oxford University Press | Constructed a daily FEARS (Financial and Economic Attitudes Revealed by Search) index from search queries. Negative economic sentiment correlated with contemporaneous negative returns, followed by short-term return reversals and elevated volatility. |
| **SRC-12** | Barber, B. M., Huang, X., Odean, T., & Schwarz, C. (2022). "Attention-Induced Trading and Returns: Evidence from Robinhood Users." *Journal of Finance*, 77(6), 3141–3190. | Wiley / *Journal of Finance* (also SSRN 3715077) | Using Robintrack data, documented intense attention-induced herding among Robinhood users. Top-bought stocks each day averaged **-4.7% 20-day abnormal returns** (and up to ~-5% to -9% over the following month in extreme herding episodes, despite +14% herding-day returns). Brokerage outages reduced trading in high-attention stocks by 26% of typical retail volume (-4.37 ppt). |
| **SRC-13** | European Central Bank (ECB). *AI-based Retail Investor Sentiment Indicator with Reddit Data*. ECB Working Paper Series No. 3276. | European Central Bank | Constructs an AI-based retail sentiment indicator from Reddit discussions. Notes Reddit users are **not a random sample** of retail investors; posting spikes sharply during early-2021 meme-stock frenzy and crypto booms, with weekends showing ~5–7 percentage points lower activity than weekdays. |

---

## 3. Social Network Datasets & Manipulation Forensics

| ID | Citation | Venue / Repository | Verified Scope |
|---|---|---|---|
| **SRC-14** | Xu, J., & Livshits, B. (2019). "The Anatomy of a Cryptocurrency Pump-and-Dump Scheme." *Proceedings of the 28th USENIX Security Symposium*, pp. 1609–1625. | USENIX / arXiv: `1811.10109`; DOI: `10.5555/3361338.3361450` | Empirical forensic analysis of coordinated cryptocurrency pump-and-dump schemes organized via social messaging channels; provides detection features and ML-based anomaly identification for pre-pump accumulation and coordinated volume spikes. |
| **SRC-15** | Social Network Datasets on Reddit Financial Discussion (2024 data descriptor). | ResearchGate ID: `384698953` | Longitudinal Reddit user-post-comment interaction datasets covering **GME** (`2020-06-01` to `2021-08-31`), **AMC**, and **BB**. Captures pre-frenzy baseline, January 2021 short squeeze peak, June 2021 AMC surge, and post-event period; enables network modeling, influencer identification, and bot detection. |
| **SRC-16** | Reddit Financial Image Post Sentiment Dataset (2022). *Data in Brief*, 45, 108759. | Elsevier / OPUS Augsburg | Multimodal (image + text) sentiment features extracted from financial subreddits at 20-minute, hourly, and daily granularity (`features.csv`: Oct 1, 2021–Feb 25, 2022; `comments.csv`: Nov 12, 2021–Feb 25, 2022; `meta_time_series.csv`: Nov 14, 2021–Feb 25, 2022) with hashed submission IDs. |

---

## 4. Citation & Epistemic Hygiene Rules

- Every empirical claim in `BEHAVIORAL_KNOWLEDGE_BASE.md` maps to a source ID (`SRC-01` through `SRC-16`).
- Where a source is paywalled or restricted (e.g., proprietary brokerage/exchange order flow), its methodological findings are recorded without fabricating raw record counts or private schemas.
- **Note on SRC-07 (2026 review):** While the user prompt references a 2026 systematic literature review covering 179 studies, our verified metadata confirms the July 2026 *Journal of Behavioral and Experimental Finance* TCCM systematic review by Namboothiri, Senthilkumar, & Pandey (`DOI: 10.1016/j.jbef.2026.101218`). Specific internal table counts from behind the Elsevier paywall are flagged in `BEHAVIORAL_RESEARCH_GAPS.md` rather than guessed.