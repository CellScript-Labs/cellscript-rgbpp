# CellScript feedback · RGB++

## Dynamic EXEC index in proof summaries · Medium · Open

With compiler 1f465296 run ./scripts/check.sh and search target/artifacts/time-lock.elf.meta.json for exec-process-replacement. The summary names CellDep#0 even though the [Lock](time-lock/src/main.cell) searches by data hash. In the first [successful row](docs/time-lock.json) the code is at index 0 and the verified delegate executes at index 4. The expected summary preserves a dynamic index. Expose the index expression or label the operand dynamic. This is a reporting issue shared with [Fiber](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md).

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/time-lock.json) for the [translated entry](time-lock/src/main.cell). For example, `OtherLock` returns 64 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 15 verdicts agree, but 5 of 10 rejections have different numbers. The five different exits are in the output checks. The Rust inclusion verifier can return its own codes.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 7 | `OtherLock` | 64 | 5 |
| 8 | `ChangedData` | 64 | 5 |
| 9 | `LowerCapacity` | 64 | 5 |
| 10 | `ChangedType` | 64 | 5 |
| 11 | `SecondWrong` | 64 | 5 |
