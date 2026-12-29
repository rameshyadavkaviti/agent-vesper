# Behavioral Intelligence — Data Foundation & Evaluation Specification

**Status:** Design specification; not an implementation claim.
**Parent plan:** `BEHAVIORAL_INTELLIGENCE_PLAN.md`
**Scope:** Provider-neutral contracts, ingestion semantics, storage boundaries, temporal alignment, and evaluation.

## 1. Critical provider-access gate

Do not assume Reddit is currently available for collection. Reddit's current Responsible Builder Policy requires explicit approval before accessing Reddit data through its services and restricts automated collection, mining, and AI/ML use. Reddit's Data API terms also require compliance with approved use and may require a separate agreement for commercial use or research beyond limits. Therefore:
- Phase 1 must begin with a provider-access verification task, not a live Reddit collector.
- Obtain and archive the approval/contract and exact approved use case before enabling Reddit ingestion.
- Do not use scraping, unofficial mirrors, browser automation, or third-party datasets as a workaround unless their provenance, license, permitted purpose, and retention rights are independently verified.
- Keep the provider interface generic so an approved source can be selected without changing domain analyzers.
- Treat X as pay-per-use with endpoint-specific current prices and limits; calculate projected cost from expected resource reads before enabling it.
- Public Bluesky reads and its Jetstream/replay ecosystem are possible alternatives to evaluate, but verify applicable terms, data completeness, rate limits, and historical replay availability before choosing it.

## 2. Canonical data contracts

Use explicit schema versions and UTC timestamps in RFC 3339 or integer Unix milliseconds. Never conflate event time, publication time, observation time, and ingestion time.

### 2.1 ProviderObservation
Required fields:
- `schema_version`: stable schema version.
- `observation_id`: deterministic idempotency key derived from provider + provider object ID + revision/snapshot identity.
- `provider`: provider enum/string.
- `provider_object_id`: provider-native public object ID.
- `source_uri`: canonical public URL where available.
- `published_at`: source publication timestamp, nullable if unavailable.
- `edited_at`: source edit timestamp, nullable if unavailable.
- `observed_at`: time the adapter observed this representation.
- `ingested_at`: time it was committed to local storage.
- `content_hash`: hash of normalized content representation; never use as a substitute for deletion handling.
- `content_text`: optional, only if storage is permitted by provider terms and retention policy.
- `language`: BCP-47 tag or `und`.
- `author_scope`: provider-scoped pseudonymous namespace; no cross-provider identity resolution.
- `author_key`: keyed pseudonymous identifier only if permitted and necessary; rotate or scope by provider and retention window.
- `parent_object_id`, `thread_id`, `community_id`: nullable provider-native public relationships.
- `engagement_snapshot`: counts actually supplied by provider plus `captured_at`; do not infer missing values.
- `asset_tags`: canonical asset IDs with method and confidence.
- `collection_method`: API/stream/export and adapter version.
- `terms_version` and `approval_reference`: policy/contract evidence for this collection.
- `deletion_state`: active, deleted, unavailable, or unknown.
- `quality_flags`: structured list; never silently discard low-quality observations.

Do not require fields that a provider does not expose. Preserve explicit null/unknown values and provider capability metadata.

### 2.2 ProviderCapabilities
Per provider/endpoint record: auth mode, approved purpose, terms revision/date, available fields, historical lookback, pagination model, streaming/replay support, edit/delete visibility, maximum page size, rate-limit headers, pricing unit, retention/deletion obligations, geographic restrictions, and known sampling bias.

### 2.3 IngestionCheckpoint
`provider`, `stream_or_query_id`, `cursor`, `watermark_event_time`, `last_success_at`, `last_attempt_at`, `consecutive_failures`, `backoff_until`, `adapter_version`, `checkpoint_version`, `last_seen_object_id`.

Checkpoint updates must be transactional with persisted observations or recoverable through overlap/replay. A cursor must never advance past uncommitted observations.

### 2.4 Topic and AssetMention
Store canonical entity IDs separately from text labels. Each mention includes observation ID, canonical entity, span or extraction evidence where permitted, extraction method/version, confidence, and ambiguity status. Do not equate ticker strings with assets without issuer/network disambiguation.

### 2.5 Narrative
`narrative_id`, `version`, `label`, `description`, `parent_narrative_id`, `first_observed_at`, `last_observed_at`, `representative_observation_ids`, `membership_method`, `model_version`, `confidence`, `status`, and explicit lineage evidence. Narrative merges/splits create new versions/events; do not rewrite history.

### 2.6 BehavioralFeature
`feature_id`, `entity_id`, `window_start`, `window_end`, `computed_at`, `feature_name`, `value`, `unit`, `sample_count`, `source_coverage`, `missingness`, `quality_score`, `method`, `model_version`, `evidence_refs`, and `limitations`.

### 2.7 ForecastRecord
Persist before the outcome window starts. Required: `forecast_id`, `created_at`, `target_entity`, `target_metric`, `horizon_start`, `horizon_end`, `target_definition`, `forecast_type`, `probability_or_value`, `baseline_forecast`, `features_as_of`, `evidence_refs`, `data_cutoff`, `model_version`, `skill_versions`, `calibration_scope`, `confidence`, `invalidation_conditions`, and `abstention_reason`.

### 2.8 OutcomeRecord
Append-only outcome linked to forecast ID: `measured_at`, `target_value`, `realized_class`, `market_data_refs`, `measurement_method`, `missing_or_censored_reason`, and `revision`. Never overwrite the original forecast after observing outcomes.

## 3. Storage and ingestion semantics

- Separate immutable observation/event records from mutable operational state (checkpoints, provider health, current materialized views).
- Enforce uniqueness on `(provider, provider_object_id, revision_or_snapshot_key)`; if the provider has no revision ID, retain time-stamped engagement snapshots separately from content identity.
- Use upsert only for current materialized state. Preserve prior content/engagement snapshots when retention terms allow.
- Implement bounded page sizes, bounded concurrency, request timeouts, retry with exponential backoff and jitter, and provider-aware rate-limit handling.
- Treat 401/403 as authorization/configuration failures, not retry loops. Treat 429 using provider reset/retry headers. Treat 5xx/network errors as bounded retry candidates.
- Persist each page's observations and cursor atomically. Use overlapping time windows where pagination order can shift; deduplicate by provider-native identity.
- Detect gaps using expected cursor continuity, event-time watermarks, and page-boundary overlap. Expose gap state; do not fabricate missing data.
- Make backfill jobs bounded by date range, asset/topic, page count, and spend budget. They must be resumable and cancellable.
- Build deletion propagation: provider deletion/takedown must remove retained content and derived user-linked content where required. Keep only minimal tombstone/audit data if legally permitted.
- Retain only data necessary for the approved purpose. Define provider-specific TTL and deletion sweeps before production collection.
- Do not store raw user profile data unless essential, permitted, and explicitly justified. Prefer aggregate and provider-scoped pseudonymous representations.

## 4. Four analyzer output contracts

All analyzers return a common envelope:
`analysis_id`, `domain`, `schema_version`, `entity_scope`, `window`, `computed_at`, `source_coverage`, `sample_size`, `data_quality`, `observed_facts`, `derived_features`, `hypotheses`, `contrary_evidence`, `confidence_method`, `limitations`, `abstentions`, `model_version`, `skill_version`, `evidence_refs`.

### Social Psychology
Aggregate indicators: emotional tone distribution, urgency, identity/tribal framing, authority references, disagreement/polarization, uncertainty, trust-related language, attention contagion, and disengagement. Distinguish emotion expressed in text from actual emotion or behavior. Require labeled evaluation and abstain for low sample size or language mismatch.

### Sociology & Network Science
Graph nodes should be public observations or provider-scoped pseudonymous accounts only where terms permit. Edges must encode observed relation type (reply, repost, quote, mention, public interaction) and timestamp. Compute temporal communities, centrality, bridge roles, concentration, diffusion paths, and coordinated-activity candidates. Do not infer private ties, common ownership, or human identity.

### Behavioral Economics
Use aggregate discourse and market proxies only: reference-price language, loss/gain framing, urgency, trend-chasing language, stated risk appetite, attention shifts, and independently observed market/liquidation metrics. Do not claim disposition effect or loss aversion at the individual level without linked transaction-level evidence and a lawful basis.

### Information Diffusion
Track narrative clusters, first-observed/peak/decay times, semantic drift, cross-community/platform transitions, cascade depth/breadth, and source concentration. Distinguish first observed from true origin. Cross-platform propagation requires common public evidence, not identity matching.

## 5. Market and Stellar temporal alignment

- Market observations need `event_at`, `observed_at`, `ingested_at`, venue, pair, asset issuer/network identity, units, and source.
- Social features are computed only from observations whose `observed_at` and `published_at` are no later than the forecast cutoff, with explicit policy for delayed ingestion.
- Define fixed horizons and target labels before testing (e.g. forward return, realized volatility, spread/depth deterioration); do not tune labels after inspecting test outcomes.
- Join on UTC event-time windows and preserve sampling frequency. Never forward-fill social activity across missing collection periods without a missingness flag.
- Use lagged features and strict train/validation/test time splits. Purge overlapping target windows and apply an embargo where labels overlap.
- Compare against simple baselines: persistence/no-change, market-only features, and market + social features. The question is incremental predictive value, not whether social sentiment correlates with price.
- Include market regime, liquidity, volatility, and major-event stratification. Test reverse causality and common-cause explanations.

## 6. Evaluation protocol

### Data and label quality
- Build a versioned human-labeled gold set stratified by platform, language, asset, market regime, and time.
- Define annotation guidelines and measure inter-annotator agreement; retain ambiguous/uncertain labels.
- Measure coverage, recall of ingestion, duplicates, freshness, missingness, deletion compliance, language performance, and source outages.

### Classification and extraction
- Report precision, recall, F1, per-class confusion, macro/micro averages, and confidence intervals.
- For probabilities report Brier score, log loss, reliability diagrams, calibration error, and sample counts by regime.
- For narrative clustering report cluster purity/coverage, stability under resampling, split/merge consistency, and human review.
- For graph outputs report sensitivity to sampling and missing edges; avoid presenting centrality as causal influence.

### Forecasting
- Use chronological walk-forward evaluation, not random splits.
- Keep a final untouched holdout and record every experiment/hyperparameter trial to control multiple testing.
- Report directional accuracy only alongside calibration and proper scoring rules; compare with market-only baselines.
- Include costs only for a later paper-execution layer; first establish that the feature has stable out-of-sample predictive information.
- Report confidence intervals, effect sizes, regime breakdowns, null periods, abstention rate, and failure cases.
- Require stability across time windows and assets before claiming generalization.

### Promotion gates
Research prototype -> shadow observations -> forecast logging -> walk-forward validated candidate -> paper-trading evaluation -> separately reviewed risk/strategy integration. Behavioral outputs never directly enable a trade or bypass risk controls.

## 7. First engineering milestones

1. Add provider capability/approval registry and fail-closed provider state (`unapproved` by default).
2. Implement canonical schemas and migrations with contract tests.
3. Implement a deterministic fixture/replay adapter first; it validates ingestion without making external requests.
4. Implement checkpoint, deduplication, deletion, retention, rate-limit, and recovery semantics.
5. Add one real provider adapter only after approval/access and legal-use gates are documented.
6. Build baseline analyzers and labeled evaluation sets.
7. Join to existing market evidence and create immutable forecast/outcome ledger.

## 8. Non-negotiable invariants
- No provider access without verified authorization for the exact use case.
- No model training on provider content unless explicit rights permit it.
- No identity resolution across platforms.
- No hidden look-ahead or overwritten forecasts.
- No treating social signals as causal facts or direct trade instructions.
- No signer, transaction, or risk-policy authority in this subsystem.
- Fail closed on unknown provider policy, stale data, cursor uncertainty, or deletion/retention uncertainty.