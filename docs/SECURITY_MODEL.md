# VESPER Security and Authority Model

## Trust boundaries

- **Research/analysis runtime:** untrusted with respect to signing authority. It may read public data, normalize evidence, calculate features, and propose decisions.
- **Wallet observer:** public-key-only read access. It cannot sign or submit transactions.
- **Policy engine:** deterministic validation of exposure, limits, network, asset, destination, amount, fees, freshness, and kill-switch state.
- **Signer:** isolated component that holds the signing secret. It accepts only canonical transaction envelopes and independently validates all transaction fields before signing.
- **Operator:** controls provisioning of secrets, live-mode activation, and emergency shutdown.

## Secret handling

- Never request a secret key, seed phrase, or secret-bearing file in chat.
- Never put secret material in GitHub, environment dumps, application logs, traces, exception messages, database rows, or model prompts.
- Provision the secret only through the dedicated secret manager for the isolated signer.
- The analysis runtime must never receive the secret as an ordinary environment variable.
- Public account IDs and public keys are not secrets, but must still be handled carefully to avoid accidental disclosure of user activity.
- A missing or malformed secret must fail closed; there is no fallback key or development key in production.

## Transaction authorization

Every transaction candidate must carry:
- unique intent/idempotency ID;
- explicit network identifier;
- source account public key;
- destination and asset identifiers;
- amount and maximum fee;
- sequence number or a safely refreshed sequence policy;
- transaction time bounds;
- strategy/configuration version;
- evidence snapshot IDs;
- risk evaluation result;
- operator/automation authorization scope.

The signer must reconstruct or decode the transaction and compare every field against the approved envelope. A model-generated text description is not an authorization artifact.

## Fail-safe behavior

- Reject stale or incomplete market/account data.
- Reject unknown assets, unexpected issuers, unauthorized destinations, malformed amounts, and unsupported operations.
- Enforce per-order, per-asset, per-account, daily-loss, drawdown, and aggregate-exposure limits.
- Use a global kill switch that blocks new signing immediately.
- Never blindly retry a transaction whose submission outcome is uncertain; reconcile by transaction hash first.
- Record intent, policy result, signed transaction hash, submission response, and final ledger result without storing the secret.
- Treat signing and submission as separate capabilities with separate controls.

## Activation gate

Adding a wallet secret is not sufficient to activate an autonomous trading agent. The system must first pass paper-trading evaluation, policy adversarial tests, signer isolation review, testnet end-to-end tests, recovery drills, and explicit operator activation. Live execution remains disabled by default.


## Isolated signer implementation contract

The proposed signer process, secret boundary, transaction envelope, validation rules, and release gates are specified in docs/SIGNER_ARCHITECTURE.md. The signer is not implemented. The analysis runtime must never read the signing secret, and signing remains disabled until Testnet and adversarial validation are complete.


## Isolated signer implementation contract

The proposed signer process, secret boundary, transaction envelope, validation rules, and release gates are specified in docs/SIGNER_ARCHITECTURE.md. The signer is not implemented. The analysis runtime must never read the signing secret, and signing remains disabled until Testnet and adversarial validation are complete.


## Global kill switch

The global kill switch is a server-side runtime setting, defaults to active, and only the explicit case-insensitive value false disables it. Caller-supplied request fields cannot turn it off. Intent validation and risk evaluation combine caller inputs with this server-side state; signing and trade execution remain disabled regardless.


## Implemented isolated signer process

The Rust runtime communicates with a Node signer over a permission-restricted Unix socket. The entrypoint writes the signing secret only to an ephemeral file owned by the signer OS user, removes the secret from the shell environment, and starts the signer with a clean environment. The Rust runtime process never receives the secret. The signer validates the XDR, source, Mainnet passphrase, offer pair/issuer, fee, sequence, time bounds, notional, and live order-book deviation. It signs only; it has no transaction submission client. The global kill switch and complete-portfolio evidence gate block signing by default.
