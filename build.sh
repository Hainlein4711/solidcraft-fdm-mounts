#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs fdm-mounts.zip (without tests).
# Needs: Rust with wasm32-unknown-unknown, wasm-tools, solidcraft-cli (on PATH or in $SOLIDCRAFT_CLI).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/fdm_mounts.wasm -o fdm-mounts/fdm-mounts.wasm
"$CLI" plugin check fdm-mounts
"$CLI" plugin test fdm-mounts --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs fdm-mounts
rm -f fdm-mounts.zip
(cd fdm-mounts && zip -rq ../fdm-mounts.zip plugin.json fdm-mounts.wasm icons)
echo "done: fdm-mounts.zip"
