# Participant interfaces · trial host review

[Decision backlog](../../spec/13-backlog.md) · [D1](../../spec/13-backlog.md#d1) · [D2](../../spec/13-backlog.md#d2) · [D3](../../spec/13-backlog.md#d3) · [D4](../../spec/13-backlog.md#d4) · [D5](../../spec/13-backlog.md#d5) · [D6](../../spec/13-backlog.md#d6) · [D7](../../spec/13-backlog.md#d7) · [D9](../../spec/13-backlog.md#d9) · [D10](../../spec/13-backlog.md#d10) · [D11](../../spec/13-backlog.md#d11) · [D12](../../spec/13-backlog.md#d12)

[Participant guide](../participants.md) · [RFC 0001](../../rfcs/0001-participant-boundary.md)

## Scope and evidence

The host reuses the machine's ReadyPrefix. P0's Coordinator still owns a fixture-specific command, outcome and image. This experiment uses generic application state instead of converting a SET into a predetermined output vector. It serializes application, releases at most one new Ready per turn and holds committed work until the corresponding durable prefix. The [real RawNode experiment](m1-review.md) remains independent. No claim of live adapter conformance, general liveness or M2 disk recovery follows.

[Integration histories](../../crates/ikadashi-runtime/tests/contract.rs) hold receipts, race reads with application, recover an isolated cut, retry an overwritten key and inject ambiguous failure. [A second service](../../crates/ikadashi-runtime/tests/publication.rs) emits two events and loses a receipt. Compile-fail examples check token construction and reuse. Run cargo xtask ci.

## Observations for review

- GET contexts and deduplication outcomes can accumulate. A production caller needs an admission and retention policy, including a bound on a single Ready and event fan-out.
- The mock commits in the same batch as staging. A live adapter must support later commit-only work, configuration changes, advancement outputs and snapshot installation. The current extension for transfer declares only the interface.
- The in-memory image is opaque and cloned. A durable codec, stream binding, recovery gating and a generation switch need independent evidence. Constructing a host from a cut assumes the caller has validated its recovery boundary.
- The synchronous application and head-only publication paths trade concurrency for simplicity. Test a slow consumer and a slow application separately before choosing an asynchronous interface.
