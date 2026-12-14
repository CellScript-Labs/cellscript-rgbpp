# CellScript feedback · RGB++

## Default build at [246a0694](compiler.rev)

15 paired numeric exits match, including 10 rejections. See the [VM measurements and replay](docs/DEFAULT.md). Keep the proof at its original witness index and include the external program when comparing group cost. The local snapshot supplies no evidence about live client synchronisation.

## Authoring v16 · Migration evidence

All 2 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Proof and wallet placement · High · Verified boundary

Run [the two-mode replay](research/mixed-bundle/) at `c4a998a86`. The 1,470 and 1,294 byte proof tables remain at 1 while the sponsor signs at 0. In the two-asset case a zero-byte slot remains at 2. Reconstruct the original proof and check its recorded digest before assigning any packing commitment. Both modes reject five stale commitments per run. The mock client under Type ID and external proof delegate stay explicit.

Both saved deployments and the independent local rerun preserve the authorization bytes. Binding a physical position and preserving the old proof leave foreign verification with the actual deployed programs. Keep #144 and #145 scoped to explicit placement and coverage.

## CLI digest deprecation · Low · Reproduced on the public dependency

The receipt build in `research/mixed-bundle/verify.sh` with the pinned public tool dependency `1f465296` emits a deprecation warning at `src/cli/commands.rs:1402` for `GenericArray::as_slice`. Both builds and receipt checks succeed. Use a slice reference directly when updating this CLI check and retain the existing digest test.

## Dynamic EXEC index in proof summaries · Medium · Open

With compiler 1f465296 run ./scripts/check.sh and search target/artifacts/time-lock.elf.meta.json for exec-process-replacement. The summary names CellDep#0 even though the [Lock](time-lock/src/main.cell) searches by data hash. In the first [successful row](docs/time-lock.json) the code is at index 0 and the verified delegate executes at index 4. The expected summary preserves a dynamic index. Expose the index expression or label the operand dynamic. This is a reporting issue shared with [Fiber](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md).

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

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

## Dynamic EXEC follow-up · 2026-12-12

Local compiler change `79b5b531c` renders `CellDep#$position` in the obligation and ProofPlan. That intermediate build still emitted zero in the numeric projection. A separate VM-only consumer compiled `time-lock` with fail-closed code generation denied, validated each result and checked the strict proof report. All selected ELF bytes matched the pinned compiler. The change affects review metadata and can change verification identities. The issue remains open on the public pin.

Local compiler `5ee88b677` removes that projection. Metadata schema 80 requires `provenance.index` in every runtime access and uses provenance v2. The independent checker rejects schema 79, a missing selector and a reintroduced top-level `index`. Rebuild proof records and metadata-bound bundles on upgrade. The same VM-only checks passed again with byte-identical ELF output. The public compiler pin and archived evidence remain unchanged.

## Signed deployment follow-up · 2026-12-12

The [node replay](docs/SIGNED_NODE.md) reproduced the output diagnostic gap at compiler `1f465296` in both trials. Changing the final recipient, mutating the first payload or transferring one shannon to the sponsor gave Rust exit 64 and translated exit 5 in the group starting at input 1. All six paired controls rejected. The missing-client, configuration and proof checks retained their expected verifier exits. Keep the existing high-priority Lock diagnostic candidate open. Never weaken the rejection to recover an error number.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 16 application transactions and 24 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/trials/0/cellscript/released/tx/witnesses/2` in [the signed receipt](docs/signed.json). Expect the builder to preserve the raw zero-byte slot. This slot is separate from the proof slot. The proof is reconstructed from the pinned upstream vector before checking the transaction.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 12 of 16 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 20 standard tables, 4 raw empty slots and 0 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 5 of 10 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 15 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Reassign the locked capacity in a valid release. Keep the mismatch on the parent side of the process boundary and retain the negative case for an absent dependency.

**Performance and maintenance.** The byte length, cycles in both outcome classes, peak stack and touched bytes match the control. The executable hash changes. A deployment must still bind the new identity. Keep the byte-length and cycle comparison in regression coverage. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

## 0.40 deployment identity · high migration impact

Reproduce with [the signed replay](research/current/) at `b52e7e278`. The previous signed records bind a different executable. Keep their deployment identities and issue fresh signatures for the new deployment. The signed Witness vectors remain [85, 1470, 0] and [85, 1294] bytes. Both modes reject stale commitments for every slot. The first vector retains its empty trailing slot. The replay uses the existing failure mapping for mismatches in the parent Lock.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.
