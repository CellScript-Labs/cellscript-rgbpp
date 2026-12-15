# Default build and signed replay

The [v17 compiler](../compiler.rev) produces both Locks and the standalone predicate.
The [time Lock](time-lock.json) agrees on 18 numerical exits (5 successful).
Two signed releases use fixed client snapshots on a local node. The
[transfer Lock](transfer.json) agrees on 24 numerical exits (2 successful)
using a [regtest proof](../fixtures/transfer.json) in CKB-VM.

| Program | Scope | Cycles total / max | Tx B total / max | Witness vector B total / max | Payload B total / max | Instructions total / max | ECALL total / max | Peak stack B | Peak touched B | ELF B | Code CKB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| time-lock | Rust | 7,875,270 / 1,122,307 | 32,067 / 2,024 | 25,003 / 1,490 | 24,763 / 1,470 | 4,797,805 / 739,331 | 275 / 25 | 6,912 | 692,224 | 140,544 | 140,605 |
| time-lock | CellScript + verifier | 8,383,496 / 1,223,574 | 32,733 / 2,061 | 25,003 / 1,490 | 24,763 / 1,470 | 4,735,703 / 744,121 | 526 / 55 | 6,736 | 684,032 | 139,352 | 139,474 |
| transfer | Rust | 5,579,903 / 447,312 | 25,382 / 1,347 | 12,774 / 634 | 12,478 / 614 | 2,725,085 / 252,074 | 379 / 24 | 5,712 | 1,249,280 | 179,792 | 179,853 |
| transfer | CellScript + verifier | 7,724,801 / 546,780 | 26,270 / 1,384 | 12,774 / 634 | 12,478 / 614 | 2,789,701 / 257,146 | 991 / 51 | 4,912 | 724,992 | 184,664 | 184,786 |

Totals include rejects. Each maximum is per transaction, except for stack
and touched memory, which take the largest single VM generation. Code size
and occupied capacity include both images for each translated deployment.
The extra CellDep costs 37 serialized bytes per transaction. The paired
Witness vectors have identical digests. The missing-verifier controls and
seven standalone predicate cases are outside these totals.

## Transfer verification

The parent checks the 36-byte seal, resolves a direct or indexed witness,
reads Bitcoin inputs and checks coverage of typed Cells. It passes two
decisions to the pinned proof engine, which applies them in protocol order
relative to configuration, SPV and version checks. The engine handles the
Bitcoin parser, normalized commitment and successor constraints. It relies on
the parent for those decisions and must never be installed as a standalone
Lock. The suite checks the engine hash against compiler metadata. Its internal
semantics remain an external obligation.

## Reproduce

Use the toolchain in the [README](../README.md#reproduce) and run these
commands at the repository root for the default CKB-VM suite.

~~~sh
./scripts/reference.sh
cargo run --locked
cargo test --locked --test replay --test witness --test failure_abi_evidence
~~~

To mine a separate transaction, run [export-transfer.sh](../scripts/export-transfer.sh)
after the reference build. It runs the original non-mock test on a disposable
archive. Random script identities change the resulting fixture. The command
leaves the recorded sample intact.

The [signed node evidence](signed.json) covers the time Lock. The earlier
[mixed SDK study](../research/mixed-bundle/) used its own deployment images.
Live synchronization and mainnet deployment remain outside this study.
No production equivalence is claimed.
