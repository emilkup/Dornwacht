#!/bin/bash
# Keep local source/cache paths out of compiler diagnostics embedded in binaries.
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${RUSTFLAGS:-}${CARGO_ENCODED_RUSTFLAGS:-}" ]]; then
    echo "Für einen vergleichbaren Build RUSTFLAGS und CARGO_ENCODED_RUSTFLAGS entfernen." >&2
    exit 1
fi
printf -v CARGO_ENCODED_RUSTFLAGS '%s\037%s\037%s' \
    "--remap-path-prefix=$HOME=/home/builder" \
    "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" \
    "--remap-path-prefix=$PWD=/dornwacht"
export CARGO_ENCODED_RUSTFLAGS
cargo build --release --locked
