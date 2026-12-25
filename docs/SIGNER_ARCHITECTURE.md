# VESPER Isolated Signer Architecture

**Status:** design decision recorded; signer implementation and testnet verification are not complete. No signing secret is currently read by the runtime.

## Candidate implementation

Use the maintained official Stellar JavaScript SDK @stellar/stellar-sdk (candidate pinned version: 17.5.0) in a minimal Node.js 22 signer process. Import offline primitives from @stellar/stellar-sdk/base so the signer does not need Horizon networking. The SDK supports StrKey/keypair primitives and transaction signing. Revalidate the selected version and release notes before implementation.

References:
- https://github.com/stellar/js-stellar-sdk
- https://www.npmjs.com/package/@stellar/stellar-sdk

## Process and secret boundary

- Keep the Rust analysis/runtime process unable to read the signing secret.
- Run the signer as a separate OS user in the same container; expose only a permission-restricted Unix domain socket.
- The entrypoint passes the signing secret only to the signer process and removes it from the parent environment before starting the Rust runtime.
- The signer never logs, serializes, returns, or persists the secret.
- If the signer is unavailable, the runtime must report signing unavailable and fail closed.
- The signer has no network submission client; it only validates and signs a transaction envelope. The Rust runtime is not allowed to bypass signer policy.

## Signed request contract

A request must include:
- schema version and unique idempotency/intent ID;
- explicit network (PUBLIC passphrase only);
- canonical unsigned transaction XDR;
- expected source account public key;
- strategy and risk-policy version;
- evidence snapshot IDs;
- operator authorization scope and expiry.

The signer independently decodes XDR and verifies the transaction. It must not trust a model-generated text description or caller-provided summary.

## Mandatory validation

- Derive the public key from the secret and match it to the expected source account.
- Require the exact Mainnet network passphrase.
- Verify source account, sequence, time bounds, memo, fee, and every operation.
- Initially allow only explicitly reviewed XLM/USDC offer operations; reject all unknown operation types and assets.
- Verify the USDC issuer, amount/notional bounds, offer price bounds, maximum fee, and allowed destination/asset policy.
- Check kill-switch and risk-policy state independently of the analysis output.
- Enforce idempotency and retain intent/transaction hashes for reconciliation.
- Never blindly retry an uncertain transaction; reconcile the hash and ledger result first.

## Release gate

1. Implement the signer and policy decoder with no Mainnet submission path.
2. Run positive and adversarial unit tests, including wrong network, wrong source, expired bounds, unsupported operation, wrong issuer, excess fee, excess notional, replay, and malformed XDR.
3. Run Testnet end-to-end signing and verification using a disposable test key.
4. Review process isolation, environment handling, socket permissions, logs, crash dumps, and recovery.
5. Keep Mainnet signing disabled until all checks pass and the operator explicitly authorizes live financial execution.

A manually added secret alone must not silently bypass these gates.
