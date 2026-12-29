# VESPER Arbitrage v1 — Scope and Safety Contract

**Mode:** Paper-only evaluation. No autonomous order placement.  
**Market:** Stellar Mainnet DEX data.  
**Paper capital:** 1,000 USDC.  
**Maximum allocation per evaluated cycle:** 10% of paper capital (100 USDC).  
**Initial strategy:** Three-leg triangular cycle evaluation.

## Why this first slice is deliberately narrow

The current runtime has a Stellar XLM/USDC order-book reader, but it does not yet have a general multi-asset order-book/path quote collector. A valid arbitrage decision needs synchronized executable quotes for all three legs, asset issuer identity, depth-aware fills, and explicit fees. A single XLM/USDC best bid/ask snapshot cannot prove a triangular opportunity.

The first implementation adds a read-only Horizon collector for an explicitly supplied three-asset cycle and a deterministic evaluator for the resulting three-leg quote bundle. It validates cycle identity, quote freshness, chained input/output amounts, fee estimates, a conservative slippage reserve, and an estimated network fee. Each evaluation is recorded in the existing evidence store.

## Live quote collector API

`POST /v1/arbitrage/live-quote`

Authenticated JSON request:

```json
{
  "asset_a": { "code": "XLM", "issuer": "..." },
  "asset_b": { "code": "TOKEN", "issuer": "G..." },
  "input_usdc": 25.0
}
```

For native XLM, pass `{"code":null,"issuer":null}`. Credit assets require both the exact asset code and issuer. The collector requests three Stellar Horizon order books in sequence for USDC → A → B → USDC, consumes bid depth for exact-input selling, and rejects incomplete depth. It requires the `X-Ledger` header on all three responses and rejects the cycle unless all three snapshots report the same ledger. The output includes best and worst fill prices, consumed levels, and amounts for each leg. Inputs are capped at 100 USDC.

The live endpoint immediately evaluates the collected quote in paper mode and persists the evaluation. Default cost assumptions are 0 bps DEX fee, 10 bps slippage reserve per leg, and 0.01 USDC estimated network fee. The network-fee estimate can be overridden with `VESPER_ARBITRAGE_NETWORK_FEE_USDC` (0–1 USDC). These are explicit simulation assumptions, not verified execution costs.

## Evaluator API

`POST /v1/arbitrage/evaluate`

Requires existing bearer-token authentication. Input is a three-leg quote bundle:

- `asset_a`, `asset_b`, `asset_c`: distinct asset identifiers, representing the three assets in the cycle. Callers must preserve correct asset order in quote metadata.
- `input_usdc`: initial amount, capped at 100 USDC per cycle.
- `leg1_output`, `leg2_input`, `leg2_output`, `leg3_input`, `leg3_output_usdc`: quoted amounts. Adjacent leg input/output values must match within a strict numeric tolerance.
- `leg1_fee_bps`, `leg2_fee_bps`, `leg3_fee_bps`: caller-supplied fee estimates.
- `slippage_buffer_bps`: per-leg reserve, applied across all three legs.
- `estimated_network_fee_usdc`: caller-supplied network fee estimate.
- `quoted_at_ms`: quote timestamp; future or stale quotes are rejected.
- `source`: quote provenance label.

## Important limitations

- `POST /v1/arbitrage/evaluate` evaluates caller-supplied quotes. `POST /v1/arbitrage/live-quote` fetches three Horizon order books, but remains a read-only quote and simulation endpoint.
- It does not automatically discover triangular paths. The caller must supply the two intermediate assets. It consumes returned bid depth for exact-input sells and rejects insufficient depth; it does not model transaction-level partial fills or order placement.
- The live endpoint currently assumes zero DEX fee and applies a 10 bps per-leg slippage reserve plus a configurable network-fee estimate. The standalone evaluator accepts caller-supplied fee and slippage estimates. These costs are not a substitute for execution simulation.
- A `paper_candidate` is only a candidate for further simulation, not evidence that the route is executable or profitable.
- Quote staleness is a hard rejection. Production use requires synchronized, source-linked quotes for all legs.
- No transaction is built, signed, submitted, or broadcast. No wallet credentials are accessed.

## Next implementation gates

1. Add a Stellar Horizon multi-asset quote adapter with canonical asset identifiers (native or code+issuer).
2. Retrieve all three leg quotes in a bounded window and reject mismatched ledgers/timestamps.
3. Simulate depth-aware fills and partial-fill behavior rather than relying on top-of-book prices.
4. Persist source-linked quote snapshots and derive fee/slippage estimates from observable data.
5. Add historical replay and paper portfolio accounting with the 1,000 USDC virtual bankroll.
6. Compare net paper results with a no-trade baseline over sufficient observations.
7. Only after independent review, consider any separately authorized execution design.

The 1,000 USDC amount is virtual accounting capital only. The evaluator's 100 USDC per-cycle cap is a conservative initial simulation limit, not a live risk policy.

## Automatic triangular path discovery

`GET /v1/arbitrage/discover?asset_limit=30&max_paths=20&input_usdc=25`

The authenticated endpoint reads one bounded Horizon asset-catalogue page, ranks credit assets by authorized-account count (then liquidity-pool count and canonical identity), removes duplicate code+issuer pairs and USDC, and generates directed USDC → A → B → USDC paths. It evaluates a bounded number of paths with at most four concurrent cycle collectors. Each cycle requires three complete order books and a consistent Horizon ledger. Successful evaluations are sorted by estimated net paper profit and persisted to the Evidence Store.

Bounds: asset_limit 3–100, max_paths 1–50, input_usdc greater than zero and at most 100. Only one catalogue page is scanned per invocation; this is not global asset coverage. Paths with incomplete depth, missing books, ledger mismatch, or quote failures are omitted and logged. Results remain paper-only and use the existing explicit cost assumptions. No signing or transaction submission is possible.

This is a bounded first automatic-discovery implementation, not an exhaustive market-wide scanner. Full-catalogue pagination, durable discovery cursors, quote caching, historical opportunity replay, and measured fee modelling remain future gates.


## Persistent read-only discovery worker

A standalone Rust worker binary is available as `arbitrage_worker`. It traverses the Horizon `/assets` catalogue using the persisted Stellar asset cursor, stores each page in its own SQLite database, evaluates a bounded number of directed triangular paths from each page, and records successful paper evaluations. The worker resumes from the saved asset cursor after restart and starts a fresh catalogue pass after reaching the end.

Run locally or on a Linux VPS with Docker Compose:

```sh
docker compose -f compose.arbitrage-worker.yml up -d --build
docker compose -f compose.arbitrage-worker.yml logs -f
```

The service is read-only and has no signer, wallet, or transaction-submission dependency. Its SQLite volume must be retained for durable cursor/evidence state. Defaults: page size 100, up to 50 paths per page, two concurrent quote tasks, 1 second between asset pages, and 15 minutes between complete catalogue passes. These can be overridden with the environment variables in `compose.arbitrage-worker.yml`.

**Coverage boundary:** the worker traverses all Horizon asset-catalogue pages, but it does not yet evaluate every possible ordered pair across the entire catalogue. It evaluates at most the configured first path batch from each individual page. Assets on different pages are not yet paired, and a page with many assets has more possible pairs than the current 50-path cap. Therefore this is a persistent full-catalogue ingestion worker with bounded per-page quote discovery—not yet an exhaustive all-market triangular arbitrage scan. The next gate is a durable global pair cursor / pair-batch scheduler over the complete stored asset universe.

Horizon availability, request limits, and ledger consistency can delay or reject quote batches. A completed catalogue pass is not proof that every market was quoted or that any candidate is executable. Cost assumptions remain estimates; no live orders are placed.
