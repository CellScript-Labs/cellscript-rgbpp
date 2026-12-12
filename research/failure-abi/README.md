# 0.40 Failure ABI trial · RGB++ BTC time Lock

**15/15 verdicts and signed exit bytes match.** Of 10 rejected pairs, 5 matched the original exit on the control and 10 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

A changed recipient, capacity or asset must fail before the inclusion verifier can authorize the release. Seven guards share one business identity, OutputCellMismatch (64). The pinned inclusion program and the delegated proof checks stay in place.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-rgbpp/tree/7ab308c650ae726cdc3085a0fe9597b3ddc699ac). It retains the upstream reference `0c30420bab9e3ce3b7008bcac3cf254adc20df42`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| time-lock | upstream | 5 | 10 | 5414313 | 2280450 | 140544 | 6912 | 692224 |
| time-lock | control | 5 | 10 | 5920474 | 2460946 | 7064 | 4544 | 20480 |
| time-lock | mapped | 5 | 10 | 5920474 | 2460946 | 7064 | 4544 | 20480 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

The byte length, cycles in both outcome classes, peak stack and touched bytes match the control. The executable hash changes. A deployment must still bind the new identity. The selected cost comparison meets the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| time-lock | 57 → 61 | 1 | 7 | 34 → 41 | Unchanged |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Signed node execution

The two vectors cover single and multiple assets. The input groups, release to the recipient and subsequent signed spend are replayed. Twenty-two negative pairs agree. Two additional missing-delegate checks return 5 in the parent and have no Rust counterpart.

[signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
