#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/zig.sh
cd .deps/rgbpp
unset CARGO_TARGET_DIR
export RUSTFLAGS="-C target-feature=+zba,+zbb,+zbc,+zbs -C debug-assertions=yes --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export TARGET_CC="$root/scripts/riscv-clang" TARGET_AR=llvm-ar
name=btc-time-lock
cargo +1.97.1 build --locked --release --target riscv64imac-unknown-none-elf -p "$name" -p rgbpp-lock
mkdir -p "$root/target"
cp "target/riscv64imac-unknown-none-elf/release/$name" "$root/target/upstream.elf"
cp target/riscv64imac-unknown-none-elf/release/rgbpp-lock "$root/target/rgbpp-original.elf"
sha256sum "$root/target/upstream.elf" "$root/target/rgbpp-original.elf"
cd "$root"
export RUSTFLAGS="$RUSTFLAGS --remap-path-prefix=$(realpath .deps/rgbpp)=/rgbpp --remap-path-prefix=$root/.deps/rgbpp=/rgbpp"
cargo +1.97.1 build --locked --release --target riscv64imac-unknown-none-elf --manifest-path verifier/Cargo.toml
cp verifier/target/riscv64imac-unknown-none-elf/release/rgbpp-proof-delegate target/delegate.elf
cp verifier/target/riscv64imac-unknown-none-elf/release/transfer target/transfer-proof.elf
sha256sum target/delegate.elf target/transfer-proof.elf
