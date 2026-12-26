import test from "node:test";
import assert from "node:assert/strict";
import { Account, Asset, Keypair, Networks, Operation, TransactionBuilder } from "@stellar/stellar-sdk/base";
import { USDC_ISSUER, validateAndSignXdr } from "../index.mjs";

function makeRequest(overrides = {}) {
  const keypair = Keypair.random();
  const accountSequence = "100";
  const now = Math.floor(Date.now() / 1000);
  const intent = {
    schema_version: "1.0",
    intent_id: "intent-test-001",
    network: "mainnet",
    source_account: keypair.publicKey(),
    operation: "manage_sell_offer",
    selling_asset: { asset_type: "native", asset_code: null, asset_issuer: null },
    buying_asset: { asset_type: "credit_alphanum4", asset_code: "USDC", asset_issuer: USDC_ISSUER },
    amount_xlm: "10",
    price_usdc_per_xlm: "1",
    offer_id: 0,
    max_fee_stroops: 1000,
    min_time_s: 0,
    max_time_s: now + 60,
    expires_at_unix_ms: Date.now() + 30_000,
    strategy_version: "sma-0.1.0",
    risk_policy_version: "0.1.0",
    evidence_ids: [1, 2]
  };
  Object.assign(intent, {\n    amount_xlm: overrides.amount || intent.amount_xlm,\n    price_usdc_per_xlm: overrides.price || intent.price_usdc_per_xlm,\n    ...(overrides.intent || {})\n  });
  const tx = new TransactionBuilder(new Account(keypair.publicKey(), accountSequence), {
    fee: "100",
    networkPassphrase: Networks.PUBLIC
  }).addOperation(Operation.manageSellOffer({
    selling: Asset.native(),
    buying: new Asset("USDC", USDC_ISSUER),
    amount: overrides.amount || "10",
    price: overrides.price || "1",
    offerId: "0"
  })).setTimeout(60).build();
  intent.min_time_s = Number(tx.timeBounds.minTime);
  intent.max_time_s = Number(tx.timeBounds.maxTime);
  return {
    keypair,
    request: { network: "mainnet", intent, transaction_xdr: tx.toXDR() },
    deps: {
      keypair,
      killSwitchActive: false,
      nowSeconds: () => now,
      getMidPrice: async () => 1,
      getAccountSequence: async () => accountSequence
    }
  };
}

test("signs a bounded XLM/USDC offer but never submits it", async () => {
  const { request, deps } = makeRequest();
  const result = await validateAndSignXdr(request, deps);
  assert.ok(result.signed_xdr);
  assert.equal(result.submitted, false);
  assert.equal(result.signer_public_key, deps.keypair.publicKey());
});

test("rejects a wrong network and an active kill switch", async () => {
  const { request, deps } = makeRequest();
  await assert.rejects(() => validateAndSignXdr({ ...request, network: "testnet" }, deps), /wrong_network/);
  await assert.rejects(() => validateAndSignXdr(request, { ...deps, killSwitchActive: true }), /global_kill_switch_active/);
});

test("rejects an excessive offer amount and stale price", async () => {
  const tooLarge = makeRequest({ amount: "30" });
  await assert.rejects(() => validateAndSignXdr(tooLarge.request, tooLarge.deps), /order_notional_limit/);
  const stale = makeRequest({ price: "1.01" });
  await assert.rejects(() => validateAndSignXdr(stale.request, stale.deps), /limit_price_deviation_exceeded/);
});
