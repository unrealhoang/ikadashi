# ME-1 P0 review

[Decision backlog](../../spec/13-backlog.md) · [D1](../../spec/13-backlog.md#d1) · [D2](../../spec/13-backlog.md#d2) · [D3](../../spec/13-backlog.md#d3) · [D4](../../spec/13-backlog.md#d4) · [D5](../../spec/13-backlog.md#d5) · [D7](../../spec/13-backlog.md#d7) · [D8](../../spec/13-backlog.md#d8) · [D9](../../spec/13-backlog.md#d9)

## Question and experiment

Can a coordinator preserve a definitive result and its output obligations when the engine, storage and consumer finish at different times? [ME-1](../ME-1-runtime-contracts.md) gives observable answers. We wrote [histories](../../crates/ikadashi-sim/tests/p0.rs) first and isolated the call conventions in a [participant adapter](../../crates/ikadashi-sim/tests/support/mod.rs). Removing the completion epoch guard made the stale receipt history fail. Restoring it passed.

The first crash sweep exposed an adapter that compacted implicitly on restart. Separating the log base from the write origin lets a crash occur between snapshot persistence and explicit compaction. TLC also caught an inconsistent recovery rule that kept a receipt while rebuilding the full outbox. Composition now loses volatile coverage and preserves the downstream effect. Rust restores coverage as of the durable cut and can resend everything since.

## Evidence by obligation

| Area | Observed behavior | Deliberately broken configurations |
| --- | --- | --- |
| Persistence | A held Ready excludes ordinary steps. Rejection cannot release it. Immediate sends remain available. Receipts can race release. Empty batches inherit pending writes. The independent prefix oracle covers 2,059 histories through five releases. | EarlyRelease skips visibility. SkipEmpty skips the inherited write. |
| Application | A two-entry window admits consecutive committed work through known durability. Actual execution alone grants no acknowledgement. Coalesced observation exposes both results. | Volatile submits before durable evidence. Stale accepts a pre-crash completion. |
| Crash and replay | Discard an unflushed suffix, recover an unobserved flush, replay after execution before response, match request content and preserve the original IDs on retry. | ByIndex replies to the displaced request. Reset loses the sequence at restart. |
| Publication | Two fills use IDs 1 and 2. A silent command and retry consume none. The next fill gets 3. Receipt 2 alone cannot retire 1. The consumer atomically inserts the effect by ID and checks payload equality on retries. | RepeatEffect doubles a downstream effect. Gap treats a later receipt as cumulative. |
| Snapshots | Freeze an immutable cut, persist before trimming, keep the suffix and pending payloads, fence submissions, drain and revalidate. Crash on either side of a remote image switch. | Unsafe discards the only payload source. BookOnly omits payloads from the durable image. Rollback installs cut 1 after draining and trimming through 2. |
| Composition | Sweep 11 restart positions from flush through delivery of event 2. Include a lost receipt, compaction, duplicate delivery, retry and subsequent commands. Check IDs, payloads, responses and durable effects. | Composition checks the six faults Volatile, Stale, Gap, BookOnly, Reset and Rollback independently. |

## Reproduction and bounds

Run `cargo xtask ci`. The runner requires TLC exit 12 and the named invariant for each negative control. It prints the action trace. Positive configurations disable deadlock checking and allow terminal stuttering.

| Model | Distinct states | Scope |
| --- | ---: | --- |
| ReadyPrefix | 112 | One lifetime, writes 1/0/1, one deferred send per batch. Weak fairness for acquire, stage, release, flush, observe, notify and send implies drainage here. |
| Replacement | 64 | Three transactions, one displaced request, replacement and retry, at most one restart. A transaction atomically updates the log and commit metadata. |
| Publication | 230 | One market, two commands emitting two and zero events, one consumer, one optional failover. Weak fairness for apply, send and consume implies eventual delivery in this instance. Durable consumer effects are the custody boundary. |
| Composition | 7,830 | One safe history, two nonempty batches emitting two and one events, one consumer, one optional crash, peer cut 1, local cuts 1 or 2. Delivery folds in the atomic effect. The peer install retains the committed suffix. Safety only. |

## Interpretation and observations for review

Raft safety, truthful participant reports, certified same-stream cuts, durable atomic transactions and physical fencing before recovery are assumptions. The fixtures encode deterministic outputs directly and treat a no-output command as advancing the applied index. The host supplies committed work including advancement results. Rust conservatively requires a peer cut to cover the durable commit before replacing the journal. The bounded models exercise projections of the contract. There is no refinement proof, live RawNode, storage driver, production matching engine, membership protocol or general liveness claim.

The following observations are unprioritized.

- A retained snapshot makes the next mutation copy shared state. Capture clones an Arc, but foreground latency depends on history size. Measure under agreed load before choosing a persistent data structure.
- An outage spanning restart can restore more pending events than the current admission budget. Existing obligations must survive. Decide how the host reserves recovery capacity and estimates output bounds before acquiring work.
- The fixture keeps request outcomes indefinitely. An actual retention horizon changes retry semantics and image size. Define that horizon before reclaiming outcomes.
- An old writer could publish a manifest after handover even when callbacks are ignored. A storage integration needs a test for physical exclusion and ambiguous flush failure before claiming crash safety on disk.
