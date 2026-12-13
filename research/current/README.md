# Signed deployment on CellScript 0.40

Both SDKs reconstruct two signed proof releases across the Bitcoin time and RGB++ fixtures. The child proof verifier remains external.

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) produced a 7064-byte executable with 41 ProofPlan records. Its [signed projections](evidence.json) bind the new script and transaction identities. [The control](../mixed-bundle/) retains the earlier deployment. A new data hash requires its own deployment review. This experiment leaves existing Cells and production authorizations unchanged.

| Projection | Packed bytes |
| --- | ---: |
| genuine_btc_time | 2305 |
| genuine_rgbpp | 1961 |

The signed Witness vectors remain [85, 1470, 0] and [85, 1294] bytes. Both modes reject stale commitments for every slot. The first vector retains its empty trailing slot. The replay uses the existing failure mapping for mismatches in the parent Lock.

## Reproduce

Use a full clone with the [normal prerequisites](../../README.md), Node 22.18 or later and the pinned Rust toolchains. Run `./research/current/replay.sh`. It extracts [the original translation](translation.rev) under `target` and checks the new receipts with both SDKs and the VM. The final [comparison](compare.mjs) checks the executable digest, proof count, signed identities and per-step properties against the prior run. Set `CELLSCRIPT_REPO` and `CKB_SDK_REPO` to local Git checkouts to reuse pinned objects. The study covers the listed fixtures only.
