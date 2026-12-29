# Behavioral Intelligence — Implementation Plan

**Status:** Approved implementation direction; foundation branch  
**Branch:** `feat/behavioral-intelligence-foundation`  
**Priority:** Highest active product priority  
**Scope:** Four research-backed capabilities operationalized against real, timestamped public data. No trading or transaction authority.

## Objective

Turn VESPER's research packages into an operational system that observes public social discourse, reconstructs the spread and evolution of market narratives, characterizes collective behavior, and measures whether these signals have predictive value for market outcomes.

Keep distinct: what participants say; how narratives and communities change; what behavioral mechanisms may explain observations; what the market and professional capital are observably doing; and whether a relationship is predictive, causal, or merely correlated.

No private-group access, identity deanonymization, manipulative targeting, or unsupported attribution of intent.

## Four capability domains

### 1. Social Psychology
- Detect aggregate patterns such as FOMO, euphoria, urgency, fear, panic, uncertainty, capitulation, herding, authority/attention concentration, polarization, trust erosion, and disengagement.
- Treat these as patterns in sampled discourse, not assertions about an individual's internal mental state or an entire population.

### 2. Sociology & Network Science
- Model public communities, clusters, bridges, hubs, structural holes, diffusion paths, cross-community propagation, influence concentration, and synchronized amplification.
- Use platform-scoped pseudonymous identifiers. Do not infer private relationships or real-world identities from co-occurrence or correlation.
- Coordination and bot labels require evidence, confidence, false-positive controls, and alternative explanations.

### 3. Behavioral Economics
- Analyze aggregate proxies for reference dependence, loss aversion, disposition effects, trend-chasing, lottery preference, overconfidence, attention/trading behavior, retail attention, and professional/liquidity-provider flows.
- Do not infer individual holdings or trades from social text. Keep stated intent, survey responses, observed behavior, and actual execution as separate evidence classes.

### 4. Information Diffusion & Narrative Evolution
- Track narrative emergence, growth, mainstream adoption, saturation, decay, revival, semantic mutation, fragmentation, cross-platform propagation, lags, amplification, and narrative-price-volume feedback.
- Version narrative labels and lineage. Similar vocabulary alone does not establish a shared origin.

## Architecture

Implement one modular Rust-first subsystem, not four disconnected scripts or dashboards:
1. Provider adapters: platform-specific, read-only public data collection.
2. Raw observation store: immutable source reference/payload, platform, public post ID, event time, retrieval time, platform-scoped author key where permitted, language, engagement snapshot, and collection metadata.
3. Normalization and quality: canonical asset/topic references, deduplication, language, spam/coverage flags, timestamp validation, missingness, source health.
4. Feature extraction: narrative/text, aggregate behavioral, temporal, and graph features.
5. Four domain analyzers with versioned contracts.
6. Cross-domain synthesis against market, order-book, volume, and Stellar observations, retaining contradictions.
7. Read-only evidence and forecast-candidate interface. No trade authority.
8. Evaluation ledger: immutable predictions, subsequent outcomes, skill/model versions, and metrics.

All outputs classify claims as FACT, ESTIMATE, HYPOTHESIS, FORECAST, or UNKNOWN, and preserve sources, event/retrieval timestamps, sampling frame, coverage, confidence method, limitations, and evidence references.

## Data acquisition strategy

Start with sources accessible through documented, permitted APIs or public endpoints.

### Initial source order
1. Reddit public posts/comments and engagement/time metadata through an authorized access method.
2. X public posts and metadata only through an authorized API or explicitly permitted source. Design the adapter, but do not assume access or circumvent controls.
3. Public news, official announcements, public forums, and feeds where terms permit.
4. Other platforms only after measuring access reliability, terms, language coverage, cost, and incremental information value.

For each provider document access method and terms; rate limits, pagination, backfill, retention/deletion obligations; fields actually available; sampling bias; request/runtime cost; outage, retry, checkpoint, and freshness behavior.

Do not bypass authentication, paywalls, or rate limits. Avoid unnecessary personal data and cross-platform identity linking. Use platform-scoped pseudonymous identifiers and honor provider deletion/retention obligations.

### Historical and live collection
Build bounded historical backfill for selected assets/topics and incremental live polling/streaming with durable cursors, idempotent upserts, and gap detection. Store event time separately from ingestion time. Never silently fill missing periods. Make backfill resumable, quota-aware, bounded, and observable.

## First vertical slice

Deliver an end-to-end Reddit public-data slice for a small, explicit Stellar-related asset/topic watchlist:
1. Collect permitted public posts/comments and source metadata.
2. Preserve raw references and immutable observation timestamps.
3. Normalize text, language, topic/asset, and engagement snapshots.
4. Deduplicate and flag spam/low-quality observations.
5. Extract baseline sentiment/emotion, attention velocity, and narrative/topic features with model/version provenance.
6. Identify selected narrative clusters and temporal growth/decay.
7. Compare these with synchronized XLM/USDC price, volume, spread/depth, and relevant Stellar evidence already available in VESPER.
8. Persist an analysis record with coverage and limitations.
9. Produce a time-bounded forecast candidate only when evidence and evaluation protocol support it; otherwise abstain.
10. Expose results through authenticated read-only APIs.

This slice proves data-to-evidence correctness and measurement. It does not establish a profitable signal.

## Evaluation requirements

### Data quality
- Collection coverage/freshness; pagination/checkpoint gap rate; duplicate/spam rates; source availability/missingness.
- Language/topic classification quality on labeled samples.
- Annotation agreement and label uncertainty.

### Behavioral outputs
- Precision/recall/F1 with uncertainty intervals on human-labeled examples.
- Calibration of probabilities; false-positive rates for panic/FOMO and coordination/bot flags.
- Cluster stability and narrative-lineage quality.
- Coverage by platform, language, asset, and time.

### Market relevance
- Align social and market observations by event time without look-ahead.
- Use lead/lag and cross-correlation with multiple-testing controls, event studies, regime-separated results, out-of-sample and walk-forward tests.
- Test incremental value over market-only baselines.
- Require transaction-cost-aware paper evaluation before any trading relevance is claimed.

Social sentiment is not a trade signal. Correlation is not causation. Avoid look-ahead, survivorship, selection, engagement, and platform sampling biases. Preserve null/no-signal periods and abstentions.

## Runtime and resource constraints
- Keep the Rust API responsive; bound requests, batches, concurrency, retries, and in-memory queues.
- Persist observations rather than retaining unbounded timelines in memory.
- Keep SQLite only while measured write throughput, query latency, database growth, and lock behavior remain acceptable; define migration triggers.
- Do not colocate LLMs, embedding models, or bulk historical backfills inside the core API process.
- Treat the documented 512 MB Railway target as a hypothesis to measure, not validated capacity.
- External models/providers must be optional, versioned, cost-bounded, and fail closed to deterministic/unknown outputs when unavailable.

## Security, privacy, and safety
- Public read-only collection only; no posting, messaging, voting, or platform side effects.
- No provider passwords, cookies, session tokens, or API secrets in Git.
- Provider credentials belong only in the authorized runtime secret manager.
- No individual vulnerability profiling or targeting.
- No deceptive amplification, coordinated posting, market manipulation, or exploitation.
- No signer, risk-policy, order-submission, or transaction capability in the behavioral subsystem.

## Delivery sequence

### Phase 0 — Baseline and contract
- Audit current repository and merge state before implementation.
- Reconcile stale project-status documentation and record actual main/CI/deployment state.
- Define shared event, observation, topic, narrative, feature, and forecast schemas.
- Define data governance, retention, privacy, and source access constraints.

### Phase 1 — Provider and storage foundation
- Implement one permitted public provider adapter (Reddit first).
- Implement normalized observation storage, durable cursor, idempotency, and source health.
- Add contract, replay, pagination, outage, deduplication, and retention tests.

### Phase 2 — Initial analyzers
- Implement transparent baseline analyzers for topic/narrative tracking, attention velocity, and aggregate sentiment/emotion.
- Add a small labeled evaluation set and report error/coverage.
- Keep four domain boundaries explicit.

### Phase 3 — Network and cross-domain intelligence
- Add graph construction and temporal diffusion metrics where data permits.
- Add behavioral-economic proxies only where evidence is adequate.
- Join with market and Stellar evidence using event-time alignment and documented windows.

### Phase 4 — Forecast/evaluation loop
- Persist forecasts before outcomes.
- Add Brier/log loss where probabilistic, calibration, event studies, walk-forward tests, and market-only baselines.
- Report whether behavioral features add measurable predictive value.

### Phase 5 — Additional platforms
- Add X only after authorized access is established and cost/coverage analysis is documented.
- Expand other public sources only when incremental value is demonstrated.

## Definition of done
Behavioral Intelligence is not complete because four Skill files exist. The first operational release requires:
- Permitted public data collection through documented access.
- Durable, timestamped, source-linked, normalized, replayable observations.
- Four analyzers with versioned contracts and baseline implementations.
- Visible coverage, uncertainty, and limitations.
- Comparison against synchronized market/Stellar data without look-ahead.
- Predictions recorded before outcomes and evaluated out-of-sample.
- Integration tests for outages, duplicates, gaps, stale data, and malformed records.
- Authenticated, read-only endpoints.
- Documented measured resource usage and retention.
- No live trading or platform side effects.

## Explicit non-goals
- A general autonomous agent or LLM orchestration system.
- Live trading, transaction signing, or portfolio mutation.
- Scraping every social platform or claiming complete public-opinion coverage.
- Cross-platform identity resolution or real-world identity attribution.
- Private relationship inference or individual susceptibility scoring.
- Manipulative growth, coordinated posting, astroturfing, or market manipulation.
- Heavy model inference inside the Railway API process.