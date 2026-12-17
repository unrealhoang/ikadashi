# M1.5 · Three runtimes, one ordered history

[Decision backlog](../../spec/13-backlog.md) · [D1](../../spec/13-backlog.md#d1) · [D2](../../spec/13-backlog.md#d2) · [D7](../../spec/13-backlog.md#d7) · [D8](../../spec/13-backlog.md#d8) · [D11](../../spec/13-backlog.md#d11) · [D13](../../spec/13-backlog.md#d13)

Can the experimental [host](../../crates/ikadashi-runtime/src/lib.rs) coordinate three real Raft voters without changing the [KV application](../../crates/ikadashi-runtime/examples/redis/kv.rs)? Both tested histories work with the existing participant interfaces.

## Reproduce

```sh
cargo test --locked -p ikadashi-runtime --test m15 -- --nocapture --test-threads=1
cargo xtask ci
```

The [histories](../../crates/ikadashi-runtime/tests/m15.rs) run in memory. Each voter has its own application, runtime, RawNode and MemStorage. The [adapter](../../crates/ikadashi-runtime/tests/cluster/adapter.rs) encodes SET and request identity, translates Ready and forwards persistence and application proofs. No-ops advance the applied index. GET uses a unique voter/serial context for ReadIndex, including reads forwarded from followers.

The [driver](../../crates/ikadashi-runtime/tests/cluster/mod.rs) advances to the next polled deadline. Voters use deterministic election intervals of 10, 12 and 14 ticks. Each round drives each host once, completes enabled flushes and delivers messages in stable link order, preserving FIFO within each link. The failover test runs twice and compares tick, submission, flush, message summary, drop and GET records. The printed trace covers that history.

## Observations

* With voter 3 connected and its flush receipts withheld, its log contains blue. No successful append response leaves 3 and its result remains unknown. Voters 1 and 2 commit blue and a quorum GET returns blue. Releasing the receipts enables the response. All three return blue.
* In a separate run, voter 1 accepts red while isolated. Its GET stays pending through the majority election and disconnects on step-down. Voter 2 commits green with voter 3. After healing, red has disappeared and its request has no result on any voter.
* The retry goes through consensus. All three logs match, contain blue twice and are applied through the last entry. Every GET returns green. Executing the duplicate SET again would have returned blue.

| Index | Final entry | Observation |
| --- | --- | --- |
| 1 | Term 1 no-op | Voter 1 elected |
| 2 | SET blue, ID 1 | Original success |
| 3 | Term 2 no-op | Replaces isolated red, ID 2 |
| 4 | SET green, ID 3 | New majority succeeds |
| 5 | SET blue, ID 1 | Original result reused |

**Negative control run locally.** In the adapter, temporarily chain `rd.take_persisted_messages()` onto `rd.take_messages()` and leave the deferred list empty. The connected-follower test fails with `early append acknowledgement`. Restoring the split passes both histories.

## Open observations for review

* With quorum checking disabled, an isolated leader can keep unresolved reads until it learns a newer term. The fixture drops outstanding leader barriers on demotion. Decide who bounds and cancels pending reads during prolonged partitions.
* The storage permit always succeeds. A slow participant can accumulate receipts and queued work without a byte bound. D1 remains open for admission and guaranteed completion under pressure.
* The driver calls the host synchronously. A crash between a persistence acknowledgement and message handoff is outside this experiment. Revisit D2 when adding restart and replay.

These are two fixed schedules. They provide no general liveness or linearizability proof. There is no restart, snapshot, membership change, output consumer, physical durability or real network. The private codec assumes trusted fixture inputs.
