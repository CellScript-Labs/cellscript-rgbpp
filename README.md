# RGB++ in CellScript

[Earlier two-entry signed replay on 0.40](research/checked-v17/) covers 2 entries and 57 proof records in each admission mode. Both modes passed 13 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 default build](docs/DEFAULT.md)** · 42 paired numeric exits match, including 35 rejections. [Signed SDK replay](research/mixed-bundle/)

**[0.40 signed deployment](research/current/)** — Both SDKs reconstruct two signed proof releases across the Bitcoin time and RGB++ fixtures. The child proof verifier remains external.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Signed time Lock releases in both ProtocolBundle modes](research/mixed-bundle/)** · Two release layouts reproduced byte for byte on two local deployments. Bitcoin verification retains its pinned external code.

**Experimental research.** 18 BTC time Lock pairs, 24 RGB++ transfer Lock pairs and 7 isolated predicate cases. Each Lock pins a separate Rust verifier. Do not use these artifacts to control funds.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 15/15 paired verdicts and numeric exits agree, including 10 rejections. The default build now uses these errors.

| Reference | Identity |
| --- | --- |
| Original project | [RGBPlusPlus/rgbpp](https://github.com/RGBPlusPlus/rgbpp) at [`0c30420bab9e3ce3b7008bcac3cf254adc20df42`](https://github.com/RGBPlusPlus/rgbpp/tree/0c30420bab9e3ce3b7008bcac3cf254adc20df42) |
| Original authors | RGBPlusPlus contributors, including jjy and Hanssen · [Full upstream history](https://github.com/RGBPlusPlus/rgbpp/commits/0c30420bab9e3ce3b7008bcac3cf254adc20df42) |
| Upstream license | No repository-wide license found at this pin |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[BTC time Lock](time-lock/src/main.cell) · [Proof delegation](verifier/src/main.rs) · [Paired results and boundaries](docs/TIME_LOCK.md) · [Predicate study](docs/EQUIVALENCE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The Lock checks same-index outputs and invokes the original Bitcoin proof library. The [signed node trials](docs/SIGNED_NODE.md) also bind two fixed client snapshots to native Type IDs and verify the final recipient spends. Live client synchronization remains outside these fixtures.

The [transfer Lock](transfer-lock/src/main.cell) checks the predecessor seal and asset coverage. The [proof engine](verifier/src/bin/transfer.rs) verifies the Bitcoin proof and normalized commitment. The [paired transfer ledger](docs/transfer.json) uses a mined regtest transaction in CKB-VM. The signed node trials cover the time Lock.

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal --target riscv64imac-unknown-none-elf
./research/mixed-bundle/replay.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
