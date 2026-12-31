# Cognitive Integration Review

**Date:** 2026-12-31 UTC  
**Target branch:** `vesper/cognition-integration`  
**Base:** current `main` at the time the integration branch was created  
**Purpose:** integrate the already implemented cognitive memory foundation without importing unrelated paper-agent or GitHub discovery work.

## Decision

The existing `vesper/cognitive-knowledge-engine` implementation is a useful first vertical slice and has a successful branch CI run. It was not safe to merge directly because it diverged from current `main` (three commits ahead and two behind) and GitHub reported the PR as not mergeable. A clean integration branch was therefore created from current `main`, and the cognition module, API integration, and documentation were ported onto that current base.

## Integrated in this branch

- `src/cognition.rs`: bounded, provenance-aware semantic knowledge; versioned documents and supersession; episodic experience records; deterministic lexical retrieval across knowledge, experiences, and the existing compiled Skill registry.
- `src/main.rs`: shared SQLite initialization, authenticated API routes, blocking-task isolation for SQLite work, capability reporting.
- `docs/COGNITIVE_ENGINE.md`: API contracts, state authorities, safety limits, test scope, and known limitations.
- `README.md`: endpoint inventory and accurate capability description.

## Architecture contracts

| State | Authority | Update rule |
|---|---|---|
| Working context | One recall request | Ephemeral; query is not persisted |
| Semantic knowledge | Cognitive document store | Versioned, provenance-bearing, supersession is explicit |
| Episodic experience | Cognitive experience store | Append-only; stable ID; conflicting replay rejected |
| Procedural knowledge | Existing Skill registry | Compiled allowlisted handlers; explicit enablement |
| Safety and transaction policy | Existing deterministic policy modules | Not writable by cognition |

The cognitive layer can recommend context and a Skill candidate. It cannot enable or execute a Skill, modify risk policy, sign, submit, trade, or mutate a wallet.

## Review findings and residual gaps

1. **Lexical retrieval only.** No embedding model, vector index, semantic reranker, or retrieval-quality evaluation on representative production queries exists.
2. **Evaluator references are not proof.** Experience records accept caller-reported evaluator IDs and evidence references. They are auditable pointers, not independently fetched or authenticated evaluator artifacts.
3. **No financial learning.** `finance.*` task families are rejected. Trading adaptation must wait for authoritative reconciliation of realized P/L, fees, slippage, partial fills, and portfolio state.
4. **No cognitive orchestration.** The current engine assembles context and returns a recommendation; it does not plan multi-step tasks, manage persistent goals, coordinate research providers, or autonomously execute workflows.
5. **No automatic knowledge ingestion.** Research sources, provider adapters, source reliability assessment, and automated evidence-to-knowledge ingestion remain unimplemented.
6. **No forgetting/retention lifecycle for semantic and episodic data beyond hard storage caps.** A policy-driven retention and deletion lifecycle remains necessary.
7. **No tenant/role separation.** The existing bearer-token boundary is reused; scoped principals and per-operation authorization remain future security work.
8. **Operational verification pending.** A fresh CI run on this integration branch is required. No Railway deployment or production API exercise has been performed.

## Why the GitHub Skill Discovery branch was not imported

The `vesper/github-skill-learning` branch is eight commits ahead of `main` and its latest CI run passed, but it also adds a continuously running paper-agent loop and a separate GitHub discovery subsystem. The discovery implementation is read-only and keeps discovered text non-executable, but its parser is intentionally shallow, it only scans `skills/**/SKILL.md`, and its constructor currently rejects branch names containing `/`. The branch therefore needs a separate review and should not be merged as part of this cognitive foundation. It must not be treated as an automatic Skill execution or learning system.

## Why the security PR remains separate

PR #8 is an independent security-hardening change and is not folded into this feature branch. Its review should remain isolated so that security changes can be assessed and merged without coupling them to cognition feature work.

## Required next gates

1. Run fresh formatting, Clippy, Rust tests, signer tests, and release build on this integration branch.
2. Add HTTP integration tests for all four cognition routes, authorization failures, malformed bodies, and storage failures.
3. Add retrieval evaluation beyond the current small deterministic fixture; report precision/recall by task family and query class.
4. Add authenticated evaluator-artifact verification before allowing experience records to influence Skill ranking.
5. Define retention, deletion, and scoped authorization before external research ingestion.
6. Only after these gates, merge the cognition foundation. Keep scheduler, autonomous research, live financial learning, and signing disabled.

## Acceptance statement

This branch integrates a safe memory and goal-retrieval foundation with the current mainline architecture. It does **not** claim complete cognition, autonomous research, self-improvement, trading intelligence, or production readiness.
