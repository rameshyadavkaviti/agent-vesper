import { createServer } from "node:net";
import { readFileSync, unlinkSync, mkdirSync, rmSync, chmodSync } from "node:fs";
import { dirname } from "node:path";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { Keypair, TransactionBuilder, Networks } from "@stellar/stellar-sdk/base";

export const USDC_ISSUER = "GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN";
const MAX_FEE_STROOPS = 10_000n;
const MAX_NOTIONAL_USDC = 25;
const MAX_DEVIATION_BPS = 50;

function assetCode(asset) {
  return typeof asset?.getCode === "function" ? asset.getCode() : asset?.code;
}
function assetIssuer(asset) {
  return typeof asset?.getIssuer === "function" ? asset.getIssuer() : asset?.issuer;
}
function isNative(asset) {
  return typeof asset?.isNative === "function" ? asset.isNative() : asset?.type === "native";
}
function isUsdc(asset) {
  return !isNative(asset) && assetCode(asset) === "USDC" && assetIssuer(asset) === USDC_ISSUER;
}
function numberValue(value) {
  if (typeof value === "number") return value;
  if (typeof value === "string") return Number(value);
  if (value && typeof value === "object" && "n" in value && "d" in value) {
    return Number(value.n) / Number(value.d);
  }
  return Number(String(value));
}
function assetMatches(descriptor, asset) {
  if (descriptor?.asset_type === "native") return isNative(asset);
  return descriptor?.asset_type === "credit_alphanum4"
    && descriptor?.asset_code === "USDC"
    && descriptor?.asset_issuer === USDC_ISSUER
    && isUsdc(asset);
}

export async function validateAndSignXdr(request, deps) {
  const { intent, transaction_xdr: xdr, network } = request;
  if (network !== "mainnet" || intent?.network !== "mainnet") throw new Error("wrong_network");
  if (typeof intent?.intent_id !== "string" || !intent.intent_id || intent.intent_id.length > 128) throw new Error("invalid_intent_id");
  if (intent.schema_version !== "1.0" || !intent.strategy_version || intent.risk_policy_version !== "0.1.0") throw new Error("invalid_policy_metadata");
  if (!Number.isInteger(Number(intent.max_fee_stroops)) || Number(intent.max_fee_stroops) <= 0 || Number(intent.max_fee_stroops) > Number(MAX_FEE_STROOPS)) throw new Error("invalid_intent_fee_limit");
  if (!Array.isArray(intent.evidence_ids) || intent.evidence_ids.length === 0 || intent.evidence_ids.length > 50) throw new Error("invalid_evidence_references");
  const nowMs = Date.now();
  if (!Number.isFinite(Number(intent.expires_at_unix_ms)) || Number(intent.expires_at_unix_ms) <= nowMs || Number(intent.expires_at_unix_ms) > nowMs + 60_000) throw new Error("intent_expired_or_expiry_too_far");
  if (typeof xdr !== "string" || !xdr || xdr.length > 100_000) throw new Error("invalid_transaction_xdr");
  if (deps.killSwitchActive) throw new Error("global_kill_switch_active");

  const keypair = deps.keypair;
  const publicKey = keypair.publicKey();
  if (intent.source_account !== publicKey) throw new Error("wrong_intent_source");
  const tx = TransactionBuilder.fromXdr(xdr, Networks.PUBLIC);
  if (!tx || tx.constructor?.name === "FeeBumpTransaction" || !Array.isArray(tx.operations)) throw new Error("unsupported_transaction_envelope");
  if (tx.networkPassphrase !== Networks.PUBLIC) throw new Error("wrong_network_passphrase");
  if (tx.source !== publicKey) throw new Error("wrong_transaction_source");
  if (tx.signatures?.length) throw new Error("transaction_already_signed");
  if (tx.operations.length !== 1) throw new Error("exactly_one_offer_operation_required");
  if (tx.memo?.type !== "none") throw new Error("memo_not_allowed");
  if (tx.extraSigners?.length || tx.ledgerBounds || tx.minAccountSequence || tx.minAccountSequenceAge || tx.minAccountSequenceLedgerGap) {
    throw new Error("unsupported_transaction_preconditions");
  }

  const now = BigInt(deps.nowSeconds());
  const bounds = tx.timeBounds;
  if (!bounds) throw new Error("time_bounds_required");
  const minTime = BigInt(bounds.minTime);
  const maxTime = BigInt(bounds.maxTime);
  if (minTime > now || maxTime <= now || maxTime > now + 120n) throw new Error("invalid_transaction_time_bounds");
  if (Number(intent.min_time_s) !== Number(minTime) || Number(intent.max_time_s) !== Number(maxTime)) {
    throw new Error("intent_transaction_time_bounds_mismatch");
  }
  const fee = BigInt(tx.fee);
  if (fee <= 0n || fee > MAX_FEE_STROOPS || fee > BigInt(intent.max_fee_stroops)) throw new Error("fee_limit_exceeded");
  const currentSequence = BigInt(await deps.getAccountSequence(publicKey));
  if (BigInt(tx.sequence) !== currentSequence + 1n) throw new Error("stale_or_unexpected_sequence");

  const op = tx.operations[0];
  if (op.source && op.source !== publicKey) throw new Error("operation_source_mismatch");
  let amountXlm;
  let operation;
  if (op.type === "manageSellOffer") {
    operation = "manage_sell_offer";
    if (!isNative(op.selling) || !isUsdc(op.buying)) throw new Error("unsupported_asset_pair");
    amountXlm = Number(op.amount);
  } else if (op.type === "manageBuyOffer") {
    operation = "manage_buy_offer";
    if (!isUsdc(op.selling) || !isNative(op.buying)) throw new Error("unsupported_asset_pair");
    amountXlm = Number(op.buyAmount);
  } else {
    throw new Error("unsupported_operation_type");
  }
  if (operation !== intent.operation) throw new Error("intent_operation_mismatch");
  if (!assetMatches(intent.selling_asset, op.selling) || !assetMatches(intent.buying_asset, op.buying)) {
    throw new Error("intent_asset_mismatch");
  }
  const offerId = BigInt(op.offerId);
  if (offerId !== 0n || Number(intent.offer_id) !== 0) throw new Error("only_new_offers_allowed");
  const price = numberValue(op.price);
  const intendedAmount = Number(intent.amount_xlm);
  const intendedPrice = Number(intent.price_usdc_per_xlm);
  if (!Number.isFinite(amountXlm) || amountXlm <= 0 || !Number.isFinite(price) || price <= 0 || !Number.isFinite(intendedAmount) || intendedAmount <= 0 || !Number.isFinite(intendedPrice) || intendedPrice <= 0) throw new Error("invalid_offer_amount_or_price");
  if (Math.round(amountXlm * 10_000_000) !== Math.round(intendedAmount * 10_000_000)
    || Math.round(price * 100_000_000) !== Math.round(intendedPrice * 100_000_000)) {
    throw new Error("intent_offer_parameters_mismatch");
  }
  const notional = amountXlm * price;
  if (!Number.isFinite(notional) || notional > MAX_NOTIONAL_USDC) throw new Error("order_notional_limit");
  const mid = Number(await deps.getMidPrice());
  if (!Number.isFinite(mid) || mid <= 0) throw new Error("invalid_reference_market_price");
  const deviation = Math.abs(price / mid - 1) * 10_000;
  if (deviation > MAX_DEVIATION_BPS) throw new Error("limit_price_deviation_exceeded");

  tx.sign(keypair);
  return {
    signed_xdr: tx.toXDR(),
    transaction_hash: Buffer.from(tx.hash()).toString("hex"),
    signer_public_key: publicKey,
    sequence: tx.sequence,
    policy: "stellar-mainnet-xlm-usdc-new-offer-v1",
    submitted: false
  };
}

async function horizonJson(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(8_000) });
  if (!response.ok) throw new Error("horizon_read_failed");
  return response.json();
}
async function liveMidPrice(horizonUrl) {
  const url = new URL("/order_book", horizonUrl);
  url.search = new URLSearchParams({
    selling_asset_type: "native",
    buying_asset_type: "credit_alphanum4",
    buying_asset_code: "USDC",
    buying_asset_issuer: USDC_ISSUER,
    limit: "1"
  }).toString();
  const book = await horizonJson(url);
  const bid = Number(book.bids?.[0]?.price);
  const ask = Number(book.asks?.[0]?.price);
  if (!Number.isFinite(bid) || !Number.isFinite(ask) || bid <= 0 || ask <= bid) throw new Error("invalid_live_order_book");
  return (bid + ask) / 2;
}
async function liveAccountSequence(horizonUrl, publicKey) {
  const account = await horizonJson(new URL(`/accounts/${publicKey}`, horizonUrl));
  if (typeof account.sequence !== "string") throw new Error("account_sequence_unavailable");
  return account.sequence;
}

function start() {
  const secretPath = process.env.VESPER_SIGNER_SECRET_FILE;
  if (!secretPath) throw new Error("signer_secret_file_not_configured");
  let secret;
  try {
    secret = readFileSync(secretPath, "utf8").trim();
    unlinkSync(secretPath);
  } catch {
    throw new Error("signer_secret_file_unavailable");
  }
  let keypair;
  try {
    keypair = Keypair.fromSecret(secret);
  } catch {
    throw new Error("signer_secret_invalid");
  } finally {
    secret = "";
  }
  const network = process.env.STELLAR_NETWORK || "mainnet";
  if (network !== "mainnet") throw new Error("signer_network_must_be_mainnet");
  const configuredHorizonUrl = process.env.STELLAR_HORIZON_URL || "https://horizon.stellar.org";
  const parsedHorizonUrl = new URL(configuredHorizonUrl);
  if (parsedHorizonUrl.protocol !== "https:"
    || !["horizon.stellar.org", "horizon-testnet.stellar.org"].includes(parsedHorizonUrl.hostname)
    || parsedHorizonUrl.port || parsedHorizonUrl.username || parsedHorizonUrl.password
    || parsedHorizonUrl.pathname !== "/" || parsedHorizonUrl.search || parsedHorizonUrl.hash) {
    throw new Error("untrusted_horizon_origin");
  }
  const horizonUrl = parsedHorizonUrl.origin;
  const socketPath = process.env.VESPER_SIGNER_SOCKET || "/run/vesper-signer/signer.sock";
  mkdirSync(dirname(socketPath), { recursive: true });
  rmSync(socketPath, { force: true });
  const cache = new Map();
  let queue = Promise.resolve();
  const server = createServer((socket) => {
    socket.setEncoding("utf8");
    let buffer = "";
    socket.on("data", (chunk) => {
      buffer += chunk;
      if (buffer.length > 120_000) { socket.destroy(); return; }
      let newline;
      while ((newline = buffer.indexOf("\n")) >= 0) {
        const line = buffer.slice(0, newline);
        buffer = buffer.slice(newline + 1);
        queue = queue.then(async () => {
          let response;
          try {
            const req = JSON.parse(line);
            if (req.command === "status") {
              const killSwitchActive = (process.env.VESPER_KILL_SWITCH || "true").toLowerCase() !== "false";
              response = { ok: true, process_ready: true, signing_blocked: killSwitchActive, public_key: keypair.publicKey(), network: "mainnet", can_submit: false };
            } else if (req.command === "sign") {
              const digest = createHash("sha256").update(req.transaction_xdr || "").digest("hex");
              const cached = cache.get(req.intent?.intent_id);
              if (cached) {
                if (cached.digest !== digest) throw new Error("intent_id_reuse_with_different_xdr");
                response = cached.response;
              } else {
                const signed = await validateAndSignXdr(
                  { ...req, network: "mainnet" },
                  {
                    keypair,
                    killSwitchActive: (process.env.VESPER_KILL_SWITCH || "true").toLowerCase() !== "false",
                    nowSeconds: () => Math.floor(Date.now() / 1000),
                    getMidPrice: () => liveMidPrice(horizonUrl),
                    getAccountSequence: (pub) => liveAccountSequence(horizonUrl, pub)
                  }
                );
                response = { ok: true, ...signed };
                cache.set(req.intent.intent_id, { digest, response });
                if (cache.size > 500) cache.delete(cache.keys().next().value);
              }
            } else {
              throw new Error("unsupported_signer_command");
            }
          } catch (error) {
            response = { ok: false, error: error instanceof Error ? error.message : "signer_error" };
          }
          if (!socket.destroyed) socket.write(JSON.stringify(response) + "\n");
        }).catch(() => {});
      }
    });
  });
  server.listen(socketPath, () => {
    chmodSync(socketPath, 0o660);
    process.stdout.write("VESPER isolated signer ready; transaction submission disabled\n");
  });
  process.on("SIGTERM", () => server.close(() => process.exit(0)));
  process.on("SIGINT", () => server.close(() => process.exit(0)));
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try { start(); } catch { process.stderr.write("VESPER isolated signer failed closed during startup\n"); process.exit(1); }
}
