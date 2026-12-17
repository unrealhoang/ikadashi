# M1 · Three voters with controlled I/O

[Decision backlog](../../spec/13-backlog.md) · [D1](../../spec/13-backlog.md#d1) · [D2](../../spec/13-backlog.md#d2) · [D4](../../spec/13-backlog.md#d4) · [D7](../../spec/13-backlog.md#d7) · [D8](../../spec/13-backlog.md#d8) · [D10](../../spec/13-backlog.md#d10)

Run `cargo test --locked -p ikadashi-sim --test m1 -- --nocapture --test-threads=1` for the ordered trace, then `cargo xtask ci` for all regressions. Each test is its own replay schedule. Campaigns are explicit, only leaders tick, and the driver polls in voter order with FIFO delivery, dropping traffic across the specified partition. Each drive has a 512-round failure bound. No wall clock or randomized election timeout chooses the winner.

## D1 · Admission in these schedules

Reserve one exclusive Ready slot per voter before inspection. The write queue normally holds eight transactions. With one slot occupied in the saturation trial, the next Ready stays held and Storage still ends at index 2. A flush can free the slot without a tick, step, second acquisition or RawNode acknowledgement. The host retries the same batch and observes its receipt before release. Only after release does it call back into Raft.

The proposer knows the fan-out of request 64 from one input byte. A follower can see bytes on append, but `has_ready` alone supplies neither a count nor the final committed selection. Replacement can change that selection. After inspection, decode the committed entries. On log replay the same byte determines all 64 payloads. The comparison reads the stored entries again and checks IDs and payloads against the schedule. This is a decoding check within one incarnation. Restart is M2.

For this experiment a conservative whole-history output allowance is cheap. A write-only estimate would miss work delivered with no new mutation. For a larger service, bounded staging still requires a bound on the size of one acquisition plus a way to complete it independently of ordinary input. If a command can exceed all available output space, staging alone cannot guarantee progress. A service-specific limit or incremental execution with recoverable output remains open.

## D2 · Mapping the observations

| Observation | Host action |
| --- | --- |
| Ready acquired under the history bound | Classify the write for Coordinator.acquire, retain committed entries and send only take_messages immediately. |
| Entries and HardState staged under one MemStorage lock | Read back through Storage, verify the end of the replacement suffix, then report visible. |
| advance_append_async | Record release with the last Raft-delivered position. Even an empty batch records its current write dependency in an independent vector. |
| Flush, then notification | Only notification calls persist. Compare deferred_through with a scan of all released dependencies before on_persist_ready. |
| Transport handoff | Retain take_persisted_messages across the gap after acknowledgement. Check each message against its original dependency and the acknowledged prefix. |
| Committed entry eligible | Submit, observe completion, verify the next contiguous index and call advance_apply_to. Request zero encodes a silent fixture no-op. |

Only async append advancement is exercised. It returns no LightReady. Poll again for new Ready output after persistence and application. Synchronous advancement, reads, configuration changes and snapshots are outside these histories.

### Trace excerpt

[Trial a100085](https://github.com/unrealhoang/ikadashi/actions/runs/49843616068), GitHub Actions Linux, Rust 1.85.0, raft-rs 0.7.0. The connected-follower test recorded these events in order, with unrelated events omitted.

```text
n1 immediate r4 MsgAppend to 2
n2 read back 2@1 b"\x07"
n2 visible w4
n2 release r4 needs w4
n1 flush w4
n2 read back 3@1 b"\x08"
n2 visible w5
n2 release r5 needs w5
n2 release r6 needs w5
n2 flush w5
n2 observe w5
n2 acknowledge r6
n2 handoff r4 MsgAppendResponse index=2 to 1
n2 handoff r5 MsgAppendResponse index=3 to 1
n2 handoff r6 MsgHeartbeatResponse index=0 to 1
n1 step MsgAppendResponse from 2 index=2
n1 step MsgAppendResponse from 2 index=3
n1 r7 delivered 2
n1 r7 delivered 3
n1 applied 2
n1 applied 3
```

All four M1 histories passed. Forcing the first successful follower append response into handoff while its write was still unknown triggered `deferred handoff before observed durability`. The synthetic empty-batch regression remains in P0.

With voter 3 isolated, voters 1 and 2 committed request 64. After healing, voter 1 was isolated and appended request 9 twice. Voter 2 won term 2. The replacement at index 3 was a no-op and index 4 became request 2. All three stored the same committed entries after healing. Request 2 received IDs 65 and 66 and request 9 remained unknown.

## Observations for review

- If the process stops between acknowledgement and handoff, the private queue disappears. These schedules assume uninterrupted polling and healthy transport after healing. They establish no crash guarantee.
- Storage capacity here counts transactions. Variable-sized entries or unlimited transport backlog could exhaust memory even at the same transaction count. Byte budgets and overload behavior remain open.
- MemStorage plus controlled counters models truthful flush and receipt events. It cannot establish disk atomicity, writer fencing, or recovery correctness.

This is bounded experiment evidence for D1 and D2. Gate acceptance and any lasting host interface remain open.
