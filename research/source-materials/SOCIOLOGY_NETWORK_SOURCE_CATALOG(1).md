# Sociology & Network Science in Crypto History — Verified Source Catalog

**Last Verified:** December 2026  
**Scope:** Peer-reviewed graph theory, computational sociology, multilayer network analysis, developer co-contribution networks, DAO governance centralization studies, VC co-investment networks, and longitudinal forum/on-chain datasets spanning 2008–2026.

> **Verification Policy:** Only sources confirmed via bibliographic metadata, DOI, arXiv ID, university repository, or public archive records are included. Unverified secondary claims are excluded.

---

## 1. Longitudinal Forum, Transaction Graph & Migration Networks

| ID | Citation | Venue / Identifier | Verified Empirical Scope |
|---|---|---|---|
| **NET-01** | arXiv:2411.10325 (Nov 2024). *Bitcoin Research with a Transaction Graph Dataset*. | arXiv (`2411.10325`) | Combines a ~13-year Bitcoin transaction graph (**252M nodes, 785M edges, 670M transactions**) with **14,067,713 BitcoinTalk messages** across **546,440 threads** (collected late 2023; avg 26 messages and 13 unique posters/thread) and **101,186 labeled addresses** (33,000 entity-type labeled). |
| **NET-02** | Atondo Siu, G., et al. / University of Cambridge (2022–2023). *Analysis of investment scam advertisements found in Bitcointalk* & cross-platform comparison. | Cambridge CST (`eCrime2022`, `2023get.pdf`) | Longitudinal BitcoinTalk archive expanded to **24.2M+ posts across 535,300 threads** (Nov 2009–Feb 2023). Documents actor role topology (scam owners 47.45%, reporters 36.55%) and bursty activity cycles from 2010–2022. |
| **NET-03** | Ba, C. T., et al. (2022 / 2025). *Analyzing User Migration in Blockchain Online Social Networks through Network Structure and Discussion Topics on Multilayer Networks* (and 2025 temporal node representation shift study). | Univ. of Milan (`air.unimi.it/retrieve/handle/2434/1057208/3237489/3640020.pdf`); ResearchGate (`377318665`, `397473205`) | Longitudinal case study of the **Steem-to-Hive hard fork** (**1M+ registered users**). Because accounts copied across chains at fork time, identity linkage is exact without profile-matching heuristics, enabling clean measurement of community cohesion and fork-driven migration. |

---

## 2. Developer, Protocol & Payment-Channel Topology Studies

| ID | Citation | Venue / Identifier | Verified Empirical Scope |
|---|---|---|---|
| **NET-04** | *From Code to Market: Network of Developers and Correlated Returns of Cryptocurrencies* (Dec 2020). | ResearchGate (`347664902`) | Bipartite GitHub developer-to-cryptocurrency network spanning **123 interconnected cryptocurrencies**. Finds **4% of developers contribute to multiple projects** (accounting for **10% of all edits**). Bitcoin had the largest developer count (832) while Ethereum led editing activity (109,527 events). Newly formed developer links precede statistically significant increases in pairwise return synchronization over subsequent 2.5–6.5 months. |
| **NET-05** | *(De)Centralization in Blockchain Open-Source Development*. | Univ. of Hawaiʻi ScholarSpace (`514b60e3-ae77-49d8-9270-5798e441be0e`) | Empirical GitHub analysis of Ethereum OSS activity (2013–2022). Documents extreme power-law concentration: **Gini coefficient = 0.844**, with **~5% of developers contributing >80% of all activity** (top-heavy maintainer core). |
| **NET-06** | *Short Paper: A Centrality Analysis of the Lightning Network* (2022) & *Network Evolution of Centrality Maximizing Agents* (2025). | `schmiste.github.io/fc22centrality.pdf`; NIH PMC (`PMC12661409`) | Longitudinal snapshots of the Bitcoin Lightning Network (April 2019–Jan 2021; Christian Decker BLN archive updated through Sept 2023). Documents high **betweenness centrality concentration** around routing hubs and topological fragility. |

---

## 3. DAO Governance, Voting Power & Capital/VC Networks

| ID | Citation | Venue / Identifier | Verified Empirical Scope |
|---|---|---|---|
| **NET-07** | Knottenbelt, W. J., et al. (June 2026). *DAO Governance: Voting Power, Participation, and Controversy—A Review and an Empirical Analysis*. | *Distributed Ledger Technologies: Research and Practice*, 5(4), 1–25; ResearchGate (`397728414`) | Comparative empirical review of token-weighted vs. reputation/share-based DAO governance. Documents high voting-power centralization in token-based models and low voter participation driven by direct-democracy fatigue. |
| **NET-08** | GESIS / IMT Lucca (Nov–Dec 2026). *Voting Biases in Decentralized Autonomous Organization (DAO) Governance*. | IMT Lucca IRIS (`DAO_biases.pdf`) | Analyzes **127,281 Snapshot proposals** and **~51 million votes** (Oct 2020–Nov 2023). Author-selected options receive **+58.8 ppt higher voting-power share** (dropping from 45.6 to 29.7 ppt after removing author's own vote — ~1/3 mechanical, ~2/3 social/follower effect). Approval-oriented options receive **+27.1 ppt**; first-listed choices receive **+7.7 ppt**. |
| **NET-09** | ECGI Working Paper (2026). *DAO Governance*. | ECGI (`fin-1119-2025_dao_governance.pdf`) | Theoretical and empirical study using 2020–2024 major DAO voting data. Models horizontal conflict between large token holders ("whales") and small users in liquid governance systems, linking ownership concentration, trading frictions, and governance risk. |
| **NET-10** | *Co-Investment Network of ERC-20 Tokens* (March 2021). | *Frontiers in Physics* (`10.3389/fphy.2021.631659`) | Empirical bipartite co-investment network across **317 ERC-20 tokens**. Shows **85% of tokens** sit in the top 20% of valuation concentration; lower clustering coefficient (bridging structural holes) enables greater influence transmission across tokens via shared institutional investors. |

---

## 4. Social Media Bot Amplification, Manipulation & Multi-Platform Studies

| ID | Citation | Venue / Identifier | Verified Empirical Scope |
|---|---|---|---|
| **NET-11** | Nizzoli, L., Tardelli, S., Avvenuti, M., Cresci, S., Tesconi, M., & Ferrara, E. (2020). *Charting the Landscape of Online Cryptocurrency Manipulation*. | arXiv (`2001.10289`) | Maps cross-platform bot/manipulation networks on Twitter and Telegram; finds **93% of invite links shared by Twitter bots directed users into Telegram pump-and-dump channels**. |
| **NET-12** | Xu, J., & Livshits, B. (2019). *The Anatomy of a Cryptocurrency Pump-and-Dump Scheme*. | *USENIX Security 2019* (`arXiv:1811.10109`) | Forensic reconstruction of coordinated pump groups, measuring pre-pump volume drift, synchronized message bursts, and rapid post-peak liquidation into retail demand. |
| **NET-13** | Social Network Datasets on Reddit Financial Discussion (2024). | ResearchGate (`384698953`) | Timestamped user-post-comment interaction networks for GME (`2020-06-01`–`2021-08-31`), AMC, and BB; highlights heavy-tailed participation distributions applicable to crypto-adjacent retail networks. |
| **NET-14** | Hirshleifer, D., & Teoh, S. H. (2003). *Herd Behaviour and Cascading in Capital Markets*. | *European Financial Management*, 9(1), 25–66 (`10.1111/1468-036X.00207`) | Foundational taxonomy distinguishing informational cascades, reputational herding, payoff externalities, and social learning in networked markets. |