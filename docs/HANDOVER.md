# Maintaining RGB++

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-rgbpp/blob/bc7f0f2ba6e14bd0692ff447388af4286ac1644d/docs/HANDOVER.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/btc-time-lock/src/main.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

Select the verified Bitcoin result before producing a receiver output. Bind the same-index constraint and all preserved fields to a single output. A second transaction must consume a newly created Cell if further trading is required.

[The two-mode replay](../research/mixed-bundle/) binds the selected signed transactions on two deployments. A direct pairing between the translated SPV client and the RGB++ time Lock still requires a separate identity and proof review.

## Signed evidence

Reproduce the [paired deployments](SIGNED_NODE.md) with `./scripts/node.sh`. Keep the shared Type ID snapshot assumption and separate proof verifier visible in any comparison or handover.
