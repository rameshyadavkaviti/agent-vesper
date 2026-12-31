# VESPER Cognitive Knowledge and Adaptation Engine

**Status:** VERIFIED — GitHub Actions run 181 passed for the implementation and CI-fix commits.
**Scope:** Authenticated, persistent knowledge ingestion, goal-directed retrieval, and evaluator-linked experience memory.
**Authority:** Context and recommendations only. This engine cannot change the risk policy, enable Skills, execute a Skill, sign, submit, or trade.

## Runtime shape

The engine shares the existing SQLite database and keeps one authority for each kind of state:

| State | Authority | Lifetime and update rule |
|---|---|---|
| Working context | Current `/v1/cognition/recall` request | In memory for one response; raw queries are not persisted |
| Episodic memory | `cognitive_experiences` | Append-only outcome and evaluator reference; duplicate IDs are idempotent and conflicting reuse is rejected |
| Semantic memory | `cognitive_documents`, `cognitive_chunks`, and `cognitive_terms` | Versioned source documents; a new version names the document it supersedes; old versions remain auditable |
| Procedural memory | Existing `skills` registry | Versioned manifests and explicit enablement; only compiled allowlisted handlers can execute |
| Safety policy | Existing deterministic risk and transaction-policy modules | Not writable through cognition APIs |

Retrieval uses bounded lexical matching over document chunks and Skill metadata. Each document result carries source identity, URI, source timestamp when supplied, ingestion time, evidence tier, and source confidence. Enabled and disabled Skill versions are both discoverable; disabled versions cannot be recommended for the fast path. The current runtime has no embedding provider, so retrieval does not claim semantic vector search.

## Request flow

```text
Knowledge document ──> validate provenance/size ──> versioned chunks + term index
                                                        │
Goal request ──> retrieve knowledge + episodes + Skill manifests
                         │                              │
                         └──────> rank and assemble context
                                      │
                        clear Skill match / ambiguous / none
                                      │
                        recommendation only; no action

External evaluator signal ──> append outcome episode ──> deterministic reflection
                                           │
                                           └──> smoothed Skill retrieval prior
```

### Normal episode

1. A user sends a document with stable IDs, source, confidence, evidence tier, and content. The engine chunks it deterministically and stores provenance in SQLite.
2. A task request retrieves matching chunks, relevant recent task-family episodes, and matching Skill versions.
3. If one enabled Skill clears the relevance threshold and has a clear margin, the response marks it `fast_path_candidate`. Otherwise it requests deliberate review or reports no match.
4. The response includes all evidence and Skill metadata needed by a downstream reasoner. It records no raw query and takes no action.

### Disrupted episode

If the query is empty or over its resource limit, storage is unavailable, no provenance-bearing document matches, or matching Skills are disabled or ambiguous, the API rejects the input or returns a deliberate-review/no-match route. It does not guess a Skill, convert missing evidence into a fact, or fall back to financial action.

## Ingestion and retrieval contracts

### `POST /v1/cognition/knowledge`

Required JSON fields:

```json
{
  "document_id": "risk-policy-v1",
  "source_id": "vesper-risk-policy",
  "version": "1",
  "title": "Risk policy",
  "source_uri": "https://example.invalid/risk-policy",
  "source_timestamp": "2026-01-01T00:00:00Z",
  "evidence_tier": "official",
  "confidence": 0.9,
  "supersedes_document_id": null,
  "content": "..."
}
```

Allowed evidence tiers are `primary`, `official`, `peer_reviewed`, `secondary`, `internal`, and `unverified`. The timestamp is source-provided; the server separately records ingestion time. Content cannot exceed 256 KiB per document or 25 MiB total. Stable document IDs and source/version pairs are immutable. Replays with the same request return the original result; changed content or metadata under the same ID is rejected. A superseding document must refer to the same source and an existing version.

### `POST /v1/cognition/recall`

```json
{"query":"review XLM liquidity and risk evidence", "limit":8}
```

`limit` is from 1 to 20; the engine returns at most 10 knowledge chunks, 10 Skill candidates, and 5 relevant episodes. Query text is limited to 256 UTF-8 bytes and 32 distinct terms. `route` is one of `fast_path_candidate`, `deliberate_review`, or `no_match`. `recommended_skill` is present only when the best enabled Skill has lexical relevance of at least 0.50 and leads the next enabled candidate by at least 0.15 adjusted relevance. `action_taken` is always false.

### `POST /v1/cognition/experiences`

```json
{
  "experience_id":"run-2026-001",
  "task_family":"research.asset_review",
  "skill_id":"research.asset",
  "skill_version":"1.0.0",
  "outcome":"success",
  "evaluator_type":"deterministic_test",
  "evaluator_signal_id":"ci:run-2026-001",
  "evidence_reference":"test-run:run-2026-001"
}
```

`outcome` is `success`, `failure`, or `abstain`; evaluator type is `deterministic_test`, `human_verified`, or `system_observation`. The signal and evidence references are caller-reported strings and must be independently auditable. This endpoint does not fetch or validate the external evaluator artifact. A bounded deterministic reflection is derived from the reported outcome; no model self-critique is treated as evidence. Skill ranking uses a Beta-smoothed reported success rate, so a single episode has limited influence. Abstentions are retained and do not count as wins or losses.

## Resource and safety limits

- SQLite work runs in blocking tasks outside async request workers.
- Knowledge is limited to 256 KiB per document and 25 MiB total; experience memory is limited to 50,000 rows and 32 MiB of indexed episode content.
- Query length is limited to 256 bytes and 32 distinct terms; candidate Skills are capped at 256 versions per recall.
- Uploaded documents containing a Stellar secret-key-shaped token are rejected.
- User-supplied Skill code is never executed. The existing Skill registry still accepts only its allowlisted compiled handlers and keeps new versions disabled until explicit enablement.
- External evaluator IDs are references, not proof. Reported outcomes can affect retrieval ranking but cannot alter code, permissions, risk limits, or transaction authority.
- `finance.*` experience families are rejected. Strategy adaptation requires realized outcomes reconciled from an authoritative ledger; the runtime does not have that integration.
- This implementation does not calculate CVaR, PBO, or Deflated Sharpe Ratio. Those require a defensible, complete set of realized trials and tail observations.

## Verification and acceptance criteria

Rust tests cover document provenance and supersession, idempotency, secret rejection, evaluator-signal requirements, financial-learning refusal, Skill retrieval ranking, and a four-query retrieval fixture. Run 181 passed formatting, Clippy, all 33 Rust tests, signer tests, and the release build. The fixture measured precision at 1 = 1.00, recall at 5 = 1.00, and 8.03 ms for four queries on the GitHub runner. This is a small deterministic retrieval fixture, not evidence of financial performance improvement.

Acceptance for this slice:

1. Fixture precision at 1 and recall at 5 are both 1.00.
2. An identical document or experience request is idempotent; reuse of an ID with changed content is rejected.
3. Superseded knowledge is absent from retrieval, while its source history remains persisted.
4. Reported success/failure episodes change Skill ordering only through the smoothed ranking term; they never enable or execute a Skill.
5. Ungrounded outcomes and `finance.*` learning requests are rejected.
6. CI passes formatting, Clippy with warnings denied, Rust tests, signer tests, and a release build.

These criteria verify retrieval and control behavior. They do not establish better trading performance, realistic market generalization, complete source understanding, or autonomous self-modification. Financial improvement requires later ledger reconciliation and held-out walk-forward evaluation with fees, slippage, liquidity, drawdown, and tail-risk reporting.
