#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
unset CARGO_TARGET_DIR
./scripts/check.sh
for name in repeat; do
    export RUN_DIR
    RUN_DIR=$(mktemp -d "$PWD/target/receipt.XXXXXXXX")
    cp "research/mixed-bundle/$name.json" "$RUN_DIR/signed.json"
    cargo test --locked --manifest-path node/Cargo.toml receipts::fresh -- --ignored --exact | tee "$RUN_DIR/replay.log"
    grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/replay.log"
done
