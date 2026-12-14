# BTC time Lock on real proof vectors

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/bc7f0f2ba6e14bd0692ff447388af4286ac1644d/docs/TIME_LOCK.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

The [reference](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/btc-time-lock/src/main.rs) returns the asset to a specified CKB recipient after Bitcoin inclusion. The [CellScript Lock](../time-lock/src/main.cell) reads the serialized BTCTimeLock from the executing Script. It checks table offsets, scans the transaction for this Lock hash, compares each recipient Script byte by byte and preserves capacity, optional Type Script bytes and the data hash at the same absolute index.

## Bitcoin verification

The [Rust delegate](../verifier/src/main.rs) parses the full arguments and first group WitnessArgs.lock, loads configuration from output 1 of the code deployment transaction and calls the original rgbpp-core inclusion check with the transaction ID, confirmation threshold and proof. Both builds resolve [RGBPlusPlus/ckb-bitcoin-spv at 3f7a0dd](https://github.com/RGBPlusPlus/ckb-bitcoin-spv/tree/3f7a0ddf947b35c60ce6c63b7fef2005cb12d0af). Treat the [UTXO Stack experiment](https://github.com/CellScript-Labs/cellscript-bitcoin-spv) as a different reference. No cross-client compatibility is inferred.

The package binds a trusted external EXEC to the data hash in [Cell.toml](../time-lock/Cell.toml). It passes a single ASCII digit as an unused argument. The delegate obtains all inputs from CKB syscalls. The replay checks the actual executed binaries, their generations, the declared hash and `compiler_proves_internal_semantics = false`. The 29 ProofPlan records and zero strict findings apply to the parent. Retain the verifier and its trust assumption in any cost or assurance claim.

## Reproduction and results

Run `./scripts/check.sh` with the [README tools](../README.md). [Reference build](../scripts/reference.sh) uses Rust 1.97.1 in release mode with debug assertions, RISC-V bit manipulation extensions, normalized source paths and Zig 0.14.1 for target C. This measures source rebuilds. No published deployment identity is asserted.

[All rows](time-lock.json) use the [host and measurement definitions](EQUIVALENCE.md) with a 100 million cycle ceiling per transaction and a separate Lock-group trace. The [harness](../tests/support/time_lock.rs) uses the actual [SPV fixtures](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/tests/fixtures/spv-proofs.json), including client bytes, proof bytes, confirmation values and transaction IDs. The configured light-client Type identity is synthetic and auxiliary scripts always succeed. Client updates, consensus history, recipient authorization and deployment are outside the experiment.

Five accepts cover both genuine vectors, a shifted group, two group inputs and an optional Type. Ten rejections cover the supplied forged vector, five output violations, missing client or configuration, changed transaction ID and missing unlock. All verdicts agreed. The output violations return 64 in Rust and 5 in CellScript. A separate missing-delegate control rejects. Paired witness hashes agree. The additional CellDep adds 37 serialized bytes to each translated transaction. Script identities change.

| Execution | ELF bytes | Code Cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust | 140544 | 140605 | 5414313 | 2280450 | 6912 | 692224 |
| CellScript parent | 7064 | 7125 | | | 4544 | 20480 |
| Rust delegate | 132424 | 132485 | | | 6736 | 684032 |
| Both translated stages | 139488 | 139610 | 5920474 | 2460946 | | |

Totals include EXEC when reached. Successful cases cost 9.35% more cycles in aggregate. The two code Cells occupy 995 fewer CKB under the stated assumptions. The configuration Cell is separate on both sides. Memory is per generation because EXEC replaces the VM. Counting nonblank physical lines excluding full-line comments gives 102 in the reference entry and 53 plus 23 in the two translated entries. This excludes shared dependencies and packaging.

These results cover BTC time Lock fixtures only. They leave the RGB++ commitment Lock, sustained light-client operation, and both composition assurance modes open. Separate [signed node trials](SIGNED_NODE.md) cover committed spends against fixed snapshots.
