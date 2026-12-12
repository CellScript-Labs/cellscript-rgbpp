#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab="$root/research/failure-abi"
compiler=$(realpath "${1:?supply a clean CellScript checkout}")
mode=${2:---candidate}
case "$mode" in
    --control) patch=control; arm=control ;;
    --candidate|--live) patch=harness; arm=candidate ;;
    *) echo "Choose --control, --candidate or --live" >&2; exit 2 ;;
esac
(cd "$lab" && sha256sum --check SHA256SUMS)
test -f "$compiler/crates/cellscript-artifact-checker/Cargo.toml"
pin=$(git -C "$compiler" rev-parse HEAD)
test -z "$(git -C "$compiler" status --porcelain --untracked-files=normal)"
printf 'Compiler %s, reference %s\n' "$pin" "$(cat "$lab/compiler.rev")"
if [[ "$mode" == --live ]]; then
    : "${CKB_BIN:?provide a pinned CKB executable}"
    export CKB_BIN=$(realpath "$CKB_BIN")
    ./scripts/prepare.sh --node
else
    ./scripts/prepare.sh
fi
if [[ ! -f target/delegate.elf || ! -f target/upstream.elf ]]; then
    ./scripts/reference.sh
fi
mkdir -p target
trial=$(mktemp -d "$root/target/failure-abi.XXXXXXXX")
echo "Trial $trial"
base=$(cat "$lab/baseline.rev")
git cat-file -e "$base^{commit}"
git archive "$base" | tar -x -C "$trial"
cd "$trial"
git init --quiet
git apply --unidiff-zero --check "$lab/$patch.patch"
git apply --unidiff-zero "$lab/$patch.patch"
# Archive timestamps can cause stale Cargo reuse across different trials.
export CARGO_TARGET_DIR="$trial/target"
mkdir -p .deps target
ln -s "$compiler" .deps/cellscript
for dep in "$root"/.deps/*; do
    case "${dep##*/}" in cellscript|nervina) continue ;; esac
    ln -s "$dep" .deps/
done
cp "$root/target/delegate.elf" "$root/target/upstream.elf" target/
cp "$lab/$arm/"*.json docs/
if [[ "$arm" == candidate ]]; then
    cp -R "$lab/source/." .
    cp "$lab/report.json" docs/failure-report.json
fi
cargo run --locked
cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
for corpus in time-lock; do
    cmp "target/$corpus.json" "$lab/$arm/$corpus.json"
done
if [[ "$arm" == control ]]; then exit 0; fi

# Node tests use the signed harness and deployment identities from this arm.
node_dir=$(mktemp -d "$trial/target/receipts.XXXXXXXX")
git -C "$root" archive "$base" | tar -x -C "$node_dir"
cd "$node_dir"
git init --quiet
export CARGO_TARGET_DIR="$node_dir/target"
ln -s "$root/.deps" .deps
mkdir -p target/artifacts
cp "$trial"/target/*.elf target/
cp "$trial"/target/artifacts/*.elf target/artifacts/
git apply --unidiff-zero --check "$lab/node.patch"
git apply --unidiff-zero "$lab/node.patch"
if [[ "$mode" == --live ]]; then
    export RUN_DIR=$(mktemp -d "$PWD/target/fresh.XXXXXXXX")
    cargo run --locked --manifest-path node/Cargo.toml
    cp "$RUN_DIR"/signed*.json docs/
    echo "Fresh node output $RUN_DIR"
else
    cp "$lab"/signed*.json docs/
fi
cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/receipt.log
grep -Fq 'test result: ok. 2 passed; 0 failed;' target/receipt.log
