# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/246a0694582619ed54f2f2d2f53d1fc730713fe9) uses Edition 2027, authoring v16.
15 paired numeric exits match, including 10 rejections. The time Lock checks recipient outputs and delegates Bitcoin inclusion to an external verifier. The BTC time and RGB++ examples use fixed client snapshots. Both signed releases were repeated on a second local deployment. Live synchronisation and the separate RGB++ commitment Lock remain outside this study.

| Corpus | Program | Pairs | Accepted | Group cycles | Tx bytes | ELF B | CKB | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [time-lock](time-lock.json) | Rust | 15 | 5 | 7,694,763 | 26,619 | 140,544 | 140,605 | 6,912 | 692,224 |
| [time-lock](time-lock.json) | CellScript | 15 | 5 | 8,381,420 | 27,174 | 7,064 | 7,125 | 3,376 | 16,384 |

Each program runs once per fixture. Cycles and serialized transaction
bytes are sums. The rows include rejected cases. Code dependency changes
can change transaction length. Stack and touched guest page bytes are
observed maxima for the initial program. Code Cell capacity assumes the
recorded deployment layout. Include separate verifier dependencies when
estimating the total capacity. Group cycles include any executed verifier.
The JSON rows retain individual observations.

## Reproduce

Start with a full Git clone, the [project toolchain](../README.md#reproduce)
and Node 22.18 or newer with npm. From the repository root, run

```sh
./research/mixed-bundle/replay.sh
```

This includes the paired VM suite and [offline node replay](signed.json).
The [signed review](../research/mixed-bundle/) checks transaction bytes
through the generated Developer and Architect builders. The two modes
share the same [compiler revision](../compiler.rev) and use the
[pinned SDK](../research/mixed-bundle/sdk.rev).

The selected deployment identities are part of these fixtures. Any ELF
change requires fresh dependency resolution and signature review.
The [earlier project](https://github.com/CellScript-Labs/cellscript-rgbpp/tree/bc7f0f2ba6e14bd0692ff447388af4286ac1644d)
preserves its original artifacts and measurements. No production
equivalence or mainnet deployment is claimed.
