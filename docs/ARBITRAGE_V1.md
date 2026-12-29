# VESPER Arbitrage v1 — Scope and Safety Contract

**Mode:** Paper-only evaluation. No autonomous order placement.
**Market:** Stellar Mainnet DEX data.
**Paper capital:** 1,000 USDC.
**Maximum allocation per evaluated cycle:** 10% of paper capital (100 USDC).
**Initial strategy:** Three-leg triangular cycle evaluation.

## Why this first slice is deliberately narrow

The current runtime has a Stellar XLM/USDC order-book reader, but it does not yet have a general multi-asset order-book/path quote collector. A valid arbitrage decision needs synchronized executable quotes for all three legs, asset issuer identity, depth-aware fills, and explicit fees. A single XLM/USDC best bid/ask snapshot cannot prove a triangular opportunity.

The first implementation therefore adds a deterministic, authenticated evaluator for a supplied three-leg quote bundle. It validates the cycle identity, quote freshness, chained input/output amounts, configured per-leg fee estimates, a conservative slippage reserve, and an estimated network fee. It records each evaluation in the existing evidence store.

## API

`POST /v1/arbitrage/evaluate`

Requires the existing bearer-token authentication. Input is a three-leg quote bundle:

- `asset_a`, `asset_b`, `asset_c`: distinct asset identifiers. The route is USDC → asset A → asset B → USDC as represented by the supplied leg amounts; callers must preserve correct asset order in their quote metadata.
- `input_usdc`: initial amount, capped at 100 USDC per cycle.
- `leg1_output`, `leg2_input`, `leg2_output`, `leg3_input`, `leg3_output_usdc`: quoted amounts. Adjacent leg input/output values must match within a strict numeric tolerance.
- `leg1_fee_bps`, `leg2_fee_bps`, `leg3_fee_bps`: caller-supplied fee estimates.
- `slippage_buffer_bps`: per-leg reserve, applied across all three legs.
- `estimated_network_fee_usdc`: caller-supplied network fee estimate.
- `quoted_at_ms`: quote timestamp; future or stale quotes are rejected.
- `source`: quote provenance label.

## Important limitations

- This endpoint evaluates supplied quotes; it does not fetch or independently verify them.
- It does not discover triangular paths, calculate order-book depth or simulate partial fills.
- Fee and slippage values are caller-supplied estimates. The current fee calculation is a conservative budget estimate based on initial notional, not exact per-leg asset-denominated fee conversion.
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
