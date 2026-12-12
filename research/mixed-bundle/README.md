# Bitcoin proof release under a time Lock

Both ProtocolBundle modes reproduced two signed releases from the [first deployment](../failure-abi/signed.json) and again from a [fresh local deployment](repeat.json) on CKB 0.207.0. Each round uses its own keys, OutPoints and signatures. Compare the [first materialization](evidence.json) with the [repeat](repeat-review.json). Developer compiles the source. Architect validates the ELF and sidecars independently. Each uses its own builder and checks the executable against the deployment.

| Proof vector | Time Lock inputs | Witness bytes in order | Transaction bytes |
| --- | --- | --- | ---: |
| Six confirmations | 1 and 2 | 85 / 1,470 / 0 | 2,305 |
| Zero confirmations | 1 | 85 / 1,294 | 1,961 |

The sponsor signs at 0. The first time Lock input reads its Bitcoin proof at 1. Input 2, when present, has an empty slot. The [harness](src/main.rs) checks the upstream vector file digest and reconstructs the omitted unlock from the original proof with its Molecule framing. The complete witness must match the saved SHA-256. Each released Cell keeps the same capacity and payload and goes to the recipient selected in the Rust arm. The [node driver](../../node/src/main.rs) also exercises a subsequent signed spend by that recipient.

The two trials use the upstream proof vectors and a local client snapshot under Type ID. The CellScript Lock calls the [external verifier](../../verifier/) for Bitcoin inclusion. The original verifier dependency, configuration, client and sponsor remain visible in the assembled transaction. This test covers release. Locking an output or the recipient spending it later does not execute this time Lock. The 41 ProofPlan records and 13 inferred context reads cover the selected Lock.

### What the results mean

Both modes preserved every signed byte. Each rejected 5 stale slot commitments per deployment and rejected each Recipe when its entry was bound to another code hash. Both strict checks pass at the [development pin](compiler.rev). The [SDK test](check.mjs) checks the zero-argument encoder and physical location of the program. The application freezes each original witness as a whole. An encoding label gives a packer no authority to alter signatures.

[Offline receipt checks](../../node/src/receipts.rs) reconstruct the transactions, check deployment identities and signatures, and validate the recorded outcomes. Fresh local execution independently exercises the node and its rejection controls. The assurance report alone cannot attest block inclusion, foreign consensus or the behavior of a trusted child. These data do not establish an end-to-end pairing between the translated SPV and RGB++ clients.

### Reproduce

Use the [project prerequisites](../../README.md), Node 22.18 or later and a full clone including the [baseline](../failure-abi/baseline.rev). Supply Git checkouts containing the [compiler](compiler.rev) and [SDK](sdk.rev). The development revision may be unavailable on the public remote.

```bash
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
CKB_BIN=/path/to/ckb research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust --live
```

The first command regenerates both sets of archival projections, checks them against the saved results and verifies the receipts. The second also starts a local integration chain with the [pinned node revision](../../node/ckb.rev), verifies its new receipts and reconstructs their signed bytes in both modes. Fresh keys and costs vary. Public CI covers both saved record sets with `--records-only` and the public reference tests.
