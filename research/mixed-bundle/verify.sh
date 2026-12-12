#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab=$root/research/failure-abi
(cd "$lab" && sha256sum -c SHA256SUMS)
if [[ ${1:-} == --live ]]; then
    ./scripts/prepare.sh --node
    export CKB_BIN=$(realpath "${CKB_BIN:?set the pinned CKB executable}")
elif [[ $# != 0 ]]; then
    exit 2
fi
node_dir=$(mktemp -d "$root/target/mixed-receipts.XXXXXXXX")
echo "Verification directory $node_dir"
git archive "$(cat "$lab/baseline.rev")" | tar -x -C "$node_dir"
cd "$node_dir"
git init --quiet
export CARGO_TARGET_DIR="$node_dir/target"
ln -s "$root/.deps" .deps
mkdir -p target/artifacts
cp "$root/target/upstream.elf" target/
cp "$root/target/delegate.elf" target/
cp "$root/target/mixed-review/program.elf" "target/artifacts/time-lock.elf"
git apply --unidiff-zero --check "$lab/node.patch"
git apply --unidiff-zero "$lab/node.patch"
for record in "$lab/signed.json" "$root/research/mixed-bundle/repeat.json"; do
    cp "$record" docs/signed.json
    cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/receipt.log
    grep -Fq 'test result: ok. 2 passed; 0 failed;' target/receipt.log
done
if [[ ${1:-} == --live ]]; then
    RUN_DIR=$(mktemp -d "$node_dir/target/fresh.XXXXXXXX")
    export RUN_DIR
    cargo run --locked --manifest-path node/Cargo.toml
    cargo test --locked --manifest-path node/Cargo.toml receipts::fresh -- --ignored --exact | tee "$RUN_DIR/receipts.log"
    grep -Fq "test result: ok. 1 passed;" "$RUN_DIR/receipts.log"
    echo "Fresh receipts $RUN_DIR/signed.json"
fi
