#!/bin/sh
set -eu
data_dir="${VESPER_DATA_DIR:-/data}"
mkdir -p "$data_dir"
chown -R vesper:vesper "$data_dir"
mkdir -p "$data_dir/signer" /run/vesper-signer
chown -R vesper-signer:vesper-signer "$data_dir/signer" /run/vesper-signer
chmod 0770 "$data_dir/signer" /run/vesper-signer
if [ -n "${VESPER_SIGNING_SECRET:-}" ]; then
  printf '%s' "$VESPER_SIGNING_SECRET" > /run/vesper-signer/secret
  chown vesper-signer:vesper-signer /run/vesper-signer/secret
  chmod 0400 /run/vesper-signer/secret
  unset VESPER_SIGNING_SECRET
  env -i PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    VESPER_SIGNER_SECRET_FILE=/run/vesper-signer/secret \
    VESPER_SIGNER_SOCKET=/run/vesper-signer/signer.sock \
    VESPER_KILL_SWITCH="${VESPER_KILL_SWITCH:-true}" \
    STELLAR_NETWORK="${STELLAR_NETWORK:-mainnet}" \
    STELLAR_HORIZON_URL="${STELLAR_HORIZON_URL:-https://horizon.stellar.org}" \
    gosu vesper-signer node /opt/vesper-signer/index.mjs &
fi
exec gosu vesper "$@"
