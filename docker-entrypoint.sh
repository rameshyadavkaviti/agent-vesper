#!/bin/sh
set -eu
data_dir="${VESPER_DATA_DIR:-/data}"
mkdir -p "$data_dir"
chown -R vesper:vesper "$data_dir"
exec gosu vesper "$@"
