# Signed BTC time Lock trials

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/bc7f0f2ba6e14bd0692ff447388af4286ac1644d/docs/SIGNED_NODE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

[Receipts](signed.json) · [driver](../node/src/main.rs) · [independent receipt checks](../node/src/receipts.rs) · [isolated VM comparison](TIME_LOCK.md)

## Scope

Two disposable CKB integration trials use the upstream [Bitcoin proof vectors](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/tests/fixtures/spv-proofs.json). For each vector, both implementations share one live client snapshot with a native [Type ID](https://github.com/nervosnetwork/ckb/blob/f7fa4436737756f97a24e254f22c13a36316ecea/script/src/type_id.rs), sponsor and recipient. The Type ID identifies the snapshot. The experiment trusts its initial bytes and does not synchronize a Bitcoin client. No claim about a live Bitcoin chain or the separate RGB++ commitment Lock follows.

Each trial starts with one local faucet transaction. The sponsor then signs two independent deployments. Code occupies output 0 and the client Type hash occupies output 1. The translated deployment adds the pinned Rust proof delegate at output 2. Ordinary dependencies precede the secp256k1 dep group. The sponsor locks the assets in a second signed transaction on each side.

The sponsor signs input 0 of each release. The time Lock verifies the inclusion proof in witness 1. Its group covers inputs 1 and 2 in the six-confirmation trial and just input 1 in the zero-confirmation trial. Every asset returns to the designated recipient at the matching absolute output index. The recipient signs a final spend. The sponsor's signature alone fails that last check.

## Measurements

These are whole-transaction dry-run cycles for the recorded transactions that subsequently committed. Fresh keys and outpoints change signature costs. Use the [separate group traces](TIME_LOCK.md) to compare the programs directly.

| Vector | Assets | Confirmations | Original release | Translated release |
| --- | ---: | ---: | ---: | ---: |
| genuine_btc_time | 2 | 6 | 2,817,462 | 2,945,354 |
| genuine_rgbpp | 1 | 0 | 2,677,022 | 2,805,617 |

The 18 committed transactions include two setup transactions and 16 signed transactions. The 46 negative dry runs check unsigned deployment, funding and release, wrong recipient, data changes, capacity changes, missing configuration, missing client, absent or changed proof, wrong final signer and the translated program's missing delegate. Receipt checks bind the expected failing group, code hash and error number. Output violations still return 64 and 5 respectively.

## Reproduce

Follow the project [prerequisites](../README.md). Run `./scripts/check.sh` for both VM comparisons and the saved receipts. For a new local chain install a CKB 0.207.0 build environment, including Rust 1.95.0, Clang, CMake and system development tools. Run `./scripts/node.sh`. Alternatively set `CKB_BIN` to an absolute path for a binary built at [the recorded CKB revision](../node/ckb.rev). The driver uses an isolated integration chain and disposable keys. It never submits to an external endpoint.

The runner checks the confirmed transaction bytes, live outputs and consumed inputs. It prints the evidence directory and replays the fresh receipts. The live check also binds the local node binary hash. Offline checks reconstruct missing code bytes, client data and proof witnesses from the pins, recompute transaction hashes, validate dependencies and outpoints and recover all signing keys. The saved block statuses and cycles are observations. Offline replay does not independently establish consensus finality. CI runs the saved checks. No upstream proof vector or program binary needs to be vendored.
