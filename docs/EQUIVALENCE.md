# RGB++ evidence · 2026-12-12

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/bc7f0f2ba6e14bd0692ff447388af4286ac1644d/docs/EQUIVALENCE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

This page covers the original isolated Type predicate. See [BTC time Lock](TIME_LOCK.md) for the paired experiment.

## Reference and coverage

[Upstream revision](https://github.com/RGBPlusPlus/rgbpp/tree/0c30420bab9e3ce3b7008bcac3cf254adc20df42) · [Entry source](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/btc-time-lock/src/main.rs) · [Entry history](https://github.com/RGBPlusPlus/rgbpp/commits/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/btc-time-lock/src/main.rs)

The pinned release work publishes verified binaries. Distinguish published binary provenance from the behavioral checks here.

The BTC time-lock output rule preserves capacity, optional Type identity and data hash at the same transaction index while changing the Lock to the selected recipient. The experiment uses one indexed pair and a projected recipient hash in raw witness zero.

Rust contracts share RGB++ core code and Molecule schemas. The pinned project also references ckb-c-stdlib and an SPV verifier. Their binary identities and inclusion evidence are outside this test.

## Experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 7 cases with 2 expected accepts and 5 expected rejections. The test checks all rows against the tracked results. The CellScript source has 14 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2912 | 2973 | 25514 | 31629 | 1632 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

The original compares a complete recipient Script from the Lock args. This fixture supplies its hash and runs a Type predicate. It does not establish recipient provenance, Bitcoin confirmations, SPV proof validity, multi-input indexing, RGB++ commitment construction or the time-lock release.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, signed node run, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
