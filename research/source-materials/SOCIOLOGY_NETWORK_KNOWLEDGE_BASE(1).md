# Sociology & Network Science Across Crypto History — Knowledge Base

**Version:** 1.0  
**Generated:** December 2026  
**Scope:** Structural, multilayer, and temporal network analysis of the global cryptocurrency ecosystem (2008–2026) — covering communities, developers, founders, VCs, DAOs, exchanges, influencers, and cross-platform coordination.

---

## 1. Epistemic Taxonomy

- **[FACT / EMPIRICAL]** — Verified from peer-reviewed datasets, public archives, or reproducible network metrics.
- **[THEORY]** — Established graph-theoretic, computational-sociology, or economic model.
- **[INTERPRETATION]** — Cross-layer synthesis connecting documented topologies to historical events.
- **[HYPOTHESIS]** — Testable structural proposition requiring further longitudinal validation.

---

## 2. Multilayer Architecture of the Crypto Social Ecosystem

Rather than a single homogeneous graph, the crypto ecosystem operates as **five coupled network layers**:
1. **Communication & Narrative Layer** — BitcoinTalk (2009–present), Reddit, Crypto Twitter/X, Telegram, Discord, Farcaster (`NET-01`, `NET-02`, `NET-11`).
2. **Code & Protocol Development Layer** — Bipartite GitHub developer-to-repository graphs connecting engineers across chains (`NET-04`, `NET-05`).
3. **Governance & Authority Layer** — Snapshot off-chain voting graphs, on-chain DAO proposals, delegate hubs, and author-proposal framing (`NET-07`, `NET-08`, `NET-09`).
4. **Capital & Co-Investment Layer** — VC funds, institutional token treasuries, and shared ERC-20 co-investment bipartite networks (`NET-10`).
5. **Infrastructure & Settlement Layer** — Transaction graphs (Bitcoin UTXO/cluster graph) and off-chain routing overlays (Bitcoin Lightning Network) (`NET-01`, `NET-06`).

---

## 3. Core Research Questions — Structural & Empirical Answers

### Q1. Which communities and social structures are forming, growing, weakening, or fragmenting?
- **[EMPIRICAL]** Legacy single-forum hubs like **BitcoinTalk** (24.2M+ posts from 2009–2023, `NET-02`) evolved from unified technical/ideological townsquares into heavily fragmented, scam-saturated altcoin boards after 2017–2018, while active discourse migrated to real-time microblogging (X/Twitter), chat servers (Discord/Telegram), and protocol governance forums.
- **[EMPIRICAL]** **Hard-fork community splits** (exemplified by the Steem-to-Hive migration, `NET-03`) fracture social graphs along dense community-membership lines rather than random individual defection: tightly knit communities migrate or stay collectively.

### Q2. Who influences these communities, through which relationships, and with what observable evidence?
- **Core Developers (Power-Law Concentration) [EMPIRICAL]:** In Ethereum OSS development (2013–2022), **activity Gini = 0.844** — roughly **5% of developers generate >80% of all activity** (`NET-05`). Across the multi-chain GitHub graph, **4% of developers contribute to multiple cryptocurrencies** (10% of edits), serving as structural bridges (`NET-04`).
- **DAO Proposal Authors & Whales [EMPIRICAL]:** Across **127,281 Snapshot proposals (~51M votes)**, the **author-selected option captures +58.8 percentage points more voting power**; even after subtracting the author's own vote, **+29.7 ppt comes from other voters following the author's lead** (`NET-08`).
- **Institutional Co-Investment Bridges [EMPIRICAL]:** In the ERC-20 co-investment network (317 tokens), low clustering coefficients create **structural holes** that allow shared institutional investors to bridge and transmit influence across otherwise distinct token communities (`NET-10`).
- **Networked Routing Hubs [EMPIRICAL]:** In the Bitcoin Lightning Network, **betweenness centrality** concentrates routing power in a small subset of well-capitalized hub nodes (`NET-06`).
- **Automated Bot Funnels [EMPIRICAL]:** Twitter bots historically operated as hidden cross-platform bridges, with **93% of shared invite links directing users into Telegram pump-and-dump groups** (`NET-11`).

### Q3. How do ideas, beliefs, narratives, and collective behaviors travel between communities?
- **[EMPIRICAL]** Cross-project **developer bridges** transmit technical patterns and market co-movement: after two previously unconnected cryptocurrencies gain a shared GitHub developer, their **return correlation increases significantly over the following 2.5 to 6.5 months** (`NET-04`).
- **[EMPIRICAL]** **Cross-platform funnels** move narratives from public discovery feeds (X/Twitter, Reddit) into high-urgency, low-moderation coordination rooms (Telegram, Discord) (`NET-11`, `NET-12`).
- **[THEORY]** Diffusion follows **complex contagion** for ideological/identity shifts (requiring reinforcement from multiple peer neighbors) and **simple/broadcast contagion** for acute price shocks and rumor spikes (`NET-03`, `NET-14`).

### Q4. Which groups are becoming connected, isolated, polarized, or increasingly coordinated?
- **[EMPIRICAL]** **Polarization & Echo Chambers:** Governance disputes and hard forks increase modularity between competing camps (e.g., Steem vs. Hive, `NET-03`), reducing cross-community interaction edges while intensifying intra-community cohesion.
- **[EMPIRICAL]** **Coordination vs. Participation Fatigue:** Token-weighted DAOs suffer from low average voter turnout coupled with overwhelming winning margins (often driven by whales and author framing, `NET-07`, `NET-08`, `NET-09`), distinguishing *concentrated coordination* from *broad community consensus*.

### Q5. How do founder, investor, developer, institution, and community relationships shape expectations?
- **[INTERPRETATION]** Public overlap between prominent VCs, core developers, and DAO proposal authors creates **informational authority signals**. Because retail participants often observe only the *output* of these networks (a proposal going live, a token listing, a founder thread), they anchor expectations on perceived insider endorsement (`NET-08`, `NET-10`).
- **[HYPOTHESIS]** Horizontal conflicts between large token holders ("whales") and small users in liquid governance systems (`NET-09`) can erode community trust abruptly when whales rotate capital out or push self-benefiting fee/treasury proposals.

### Q6. How do network structures change across market regimes?
- **Rallies & Speculative Bubbles [EMPIRICAL / INTERPRETATION]:** Degree distributions expand sharply with low-degree newcomer inflows, cross-platform invite links surge (`NET-11`), and bursty posting clusters dominate forums (`NET-02`).
- **Crashes & Crises [EMPIRICAL / INTERPRETATION]:** Peripheral nodes disconnect abruptly, transaction/liquidity networks concentrate around major venues and routing hubs, and governance disputes/scam accusations spike (`NET-02`).
- **Prolonged Inactivity (Bear Markets) [EMPIRICAL / INTERPRETATION]:** Graph density shrinks down to the **high-centrality core** (maintainers with high OSS Gini, loyal identity-fused community nodes, and active governance delegates), increasing the relative share of high-conviction/institutional actors (`NET-03`, `NET-05`).

### Q7. Can emerging network changes reveal developing collective behavior before it becomes widely visible?
- **[EMPIRICAL]** Two documented leading structural signals exist:
  1. **Developer Co-Contribution Links:** New cross-project GitHub edges precede elevated pairwise return correlation by **2.5–6.5 months** (`NET-04`).
  2. **Pre-Pump Cross-Platform Anomalies:** Synchronized bot invite bursts and abnormal low-liquidity volume drift precede overt retail price spikes (`NET-11`, `NET-12`).
- **[INTERPRETATION]** However, **static centrality alone does not predict direction** — temporal edge formation rate, bridge novelty, and layer-to-layer divergence must be tracked jointly while strictly avoiding unverified claims of private off-chain collusion.