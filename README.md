# RGB++ in CellScript

**Experimental research.** A partial translation with 7 CellScript CKB-VM scenarios. Paired original-binary replay is outstanding. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [RGBPlusPlus/rgbpp](https://github.com/RGBPlusPlus/rgbpp) at [`0c30420bab9e3ce3b7008bcac3cf254adc20df42`](https://github.com/RGBPlusPlus/rgbpp/tree/0c30420bab9e3ce3b7008bcac3cf254adc20df42) |
| Original authors | RGBPlusPlus contributors, including jjy and Hanssen · [Full upstream history](https://github.com/RGBPlusPlus/rgbpp/commits/0c30420bab9e3ce3b7008bcac3cf254adc20df42) |
| Upstream license | No repository-wide license found at this pin |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

The BTC time-lock output rule preserves capacity, optional Type identity and data hash at the same transaction index while changing the Lock to the selected recipient. The experiment uses one indexed pair and a projected recipient hash in raw witness zero.

[CellScript source](src/main.cell) · [Original entry](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/btc-time-lock/src/main.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The original compares a complete recipient Script from the Lock args. This fixture supplies its hash and runs a Type predicate. It does not establish recipient provenance, Bitcoin confirmations, SPV proof validity, multi-input indexing, RGB++ commitment construction or the time-lock release.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, a C toolchain and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
