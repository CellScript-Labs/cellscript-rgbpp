# CellScript feedback · RGB++

## Dynamic EXEC index in proof summaries · Medium · Open

With compiler 1f465296 run ./scripts/check.sh and search target/artifacts/time-lock.elf.meta.json for exec-process-replacement. The summary names CellDep#0 even though the [Lock](time-lock/src/main.cell) searches by data hash. In the first [successful row](docs/time-lock.json) the code is at index 0 and the verified delegate executes at index 4. The expected summary preserves a dynamic index. Expose the index expression or label the operand dynamic. This is a reporting issue shared with [Fiber](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md).

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.
