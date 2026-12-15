#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Run after reference.sh. Leave the original dependencies and recorded fixture intact.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d "$PWD/target/regtest.XXXXXXXX")
git -C .deps/rgbpp archive "$(cat upstream.rev)" | tar -x -C "$work"
mkdir -p "$work/build/non-mock"
cp target/rgbpp-original.elf "$work/build/non-mock/rgbpp-lock"
cp target/upstream.elf "$work/build/non-mock/btc-time-lock"
cat scripts/export-transfer.rs >>"$work/tests/tests/non_mock_spv.rs"
export TRANSFER_FIXTURE="$work/transfer.json"
cd "$work"
unset CARGO_TARGET_DIR CARGO_PROFILE_TEST_OPT_LEVEL
cargo +1.97.1 test --locked -p tests --features non-mock-spv-tests --test non_mock_spv export_transfer -- --exact
test -s "$TRANSFER_FIXTURE"
printf 'New transaction and resolved cells in %s\n' "$TRANSFER_FIXTURE"
