# Participant interfaces · ME-1 experiment

The [application](../crates/ikadashi-runtime/examples/redis/kv.rs) owns a map and two operations. SET is a replicated command. GET is a local query after a read barrier. Neither operation knows the Raft message type, storage transaction or executor. The [driver](../crates/ikadashi-runtime/examples/redis/main.rs) owns the participants. The [mocks](../crates/ikadashi-runtime/examples/redis/mocks.rs) simulate one leader and receipt delivery in memory.

## Try it

```sh
cargo run --quiet -p ikadashi-runtime --example redis
```

Enter one line at a time. GET color returns (nil), SET color blue returns OK and GET color returns blue. End input with EOF. The example recognizes only SET and GET, folds repeated whitespace and generates a fresh request ID per line. It has no RESP framing, networking or durable storage. A real client must preserve the same identity and content across retries.

```rust
let mut host = Runtime::new(Kv::default(), Leader::at(0), Disk::memory(), Network::default());
let request = Request(RequestId(1), Set("color".into(), "blue".into()));
host.propose(request.clone())?;
while host.drive()? {}
assert_eq!(host.outcome(&request), Outcome::Executed(&()));

let reply = host.read("color".into())?;
while host.drive()? {}
assert_eq!(reply.try_recv().unwrap().as_deref(), Some("blue"));
```

Only the in-process demo completes all work by driving until idle. In a real host, return to the event source when drive reports no progress. Poll again on incoming messages, released capacity, barrier resolution and storage completions. Never block the sole driver waiting for its own read. Use tick for logical time and receive for peer input. Publication is independently driven by publish. Services with no events can use Infallible and omit a publisher.

## Who proves what?

[Participant traits](../crates/ikadashi-runtime/src/ports.rs) and [host](../crates/ikadashi-runtime/src/lib.rs) implement a subset of [ME-1](ME-1-runtime-contracts.md). The following table separates Rust constraints from runtime checks and facts that only participant implementations can establish.

| Boundary | Rust | Host check or ordering | Participant obligation |
| --- | --- | --- | --- |
| R1, R4 consensus | Exclusive mutable host. A Ready can borrow consensus through a consuming advancement closure. Visible has no public constructor. | Reserve before inspection. Return the batch after successful staging. Stop on a failed stage. | Honor the reservation for the entire write. No reentrant mutation through hidden handles. Classify messages and deliver all committed positions correctly. |
| R2, S1–S4 storage | Separate ReadyId, WriteId and Index. One owned Flush per write has consuming success and failure methods. | A private channel per lifetime routes receipts. ReadyPrefix carries earlier dependencies through empty batches. Deferred messages stay private until eligible. | Stage atomically and synchronously expose the new view. Report durable prefixes truthfully and eventually. An ambiguous failure must reach the host. Physically fence obsolete writers. |
| R3, A1–A3 application | Only the host owns mutable application access. Queries receive a shared borrow. Associated types bind the application to consensus commands. | Enforce contiguous indexes, suppress duplicate execution, store original replies, assign sequential event IDs and issue Applied after completion. | Canonical equality, deterministic atomic transitions, isolated clones, bounded costs, no side effects on replay. Interior mutability can violate purity. |
| G1, G2 gateway | Request and query types differ. Barrier consumes a private response endpoint. No direct access to the live application through Runtime. | Match ID and content. Wait for both a resolved barrier and the observed applied prefix. Dropping an unresolved context disconnects its waiter. | Use fresh stable IDs. Provide a valid quorum barrier for the correct context and revoke unresolved reads on authority loss. The mock assumes one leader. |
| T1, T2 and clock | Transport accepts the consensus message type. SnapshotTransport gives each transfer its own future. Clock supplies logical ticks only. | Ordinary handoff follows the two Raft message classes. The sample has no peer transfer loop. | Bound queues, isolate failed peers, correlate and report snapshot outcome or timeout, and schedule fairly. Replicate time inputs that affect application state. |
| B1, B2, F1 recovery | Image carries application type and private cut contents. Recovery constructs a new host with fresh channels. | Capture only between synchronous transitions. Retain deduplication, event sequence and pending payloads. | Supply a certified same-group cut and compatible suffix. Drain before replacement, exclude old writers, validate membership and publish atomically. Clone alone proves neither isolation nor low cost. |
| P1–P3 publisher | Offer borrows an immutable payload with a separate EventId. | Only the oldest pending event is offered. Retire only on affirmative custody. Replies never wait for it. | Bind the publisher to one stable stream. Return success only for durable custody. Deduplicate atomically at the downstream effect. Retry fairly after refusal. |
| F2 failure | A terminal storage fault is distinct from admission refusal. | A failed turn closes admission and outstanding queries. Later observations cannot revive that instance. | Discard the instance on panic or integrity failure. Validate recovery before serving again. |

Ownership prevents reuse of a moved token. It cannot force a participant to consume it, prove that a receipt is true or prevent colluding implementations from transferring evidence between groups. The host trusts its adapters.

## Scope and review

The host reuses the machine's ReadyPrefix. P0's Coordinator still owns a fixture-specific command, outcome and image. This experiment uses generic application state instead of converting a SET into a predetermined output vector. It serializes application, releases at most one new Ready per turn and holds committed work until the corresponding durable prefix. The [real RawNode experiment](m1-review.md) remains independent. No claim of live adapter conformance, general liveness or M2 disk recovery follows.

[Integration histories](../crates/ikadashi-runtime/tests/contract.rs) hold receipts, race reads with application, recover an isolated cut, retry an overwritten key and inject ambiguous failure. [A second service](../crates/ikadashi-runtime/tests/publication.rs) emits two events and loses a receipt. Compile-fail examples check token construction and reuse. Run cargo xtask ci.

**Unprioritized observations for review**

- GET contexts and deduplication outcomes can accumulate. A production caller needs an admission and retention policy, including a bound on a single Ready and event fan-out.
- The mock commits in the same batch as staging. A live adapter must support later commit-only work, configuration changes, advancement outputs and snapshot installation. The current extension for transfer declares only the interface.
- The in-memory image is opaque and cloned. A durable codec, stream binding, recovery gating and a generation switch need independent evidence. Constructing a host from a cut assumes the caller has validated its recovery boundary.
- The synchronous application and head-only publication paths trade concurrency for simplicity. Test a slow consumer and a slow application separately before choosing an asynchronous interface.
