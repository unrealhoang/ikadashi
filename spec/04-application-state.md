# 04 · Application state and outputs

## 4.1 Identity survives replay

Keep four identities distinct. A request names a logical operation. A committed Raft entry names its placement in history. An output event names one emitted result. An incarnation names a lifetime of local callbacks. Only the last identity changes on every restart.

The [fixture](../crates/ikadashi-machine/src/coordination.rs) compares a request number and an output vector. A command's outcome may depend on earlier committed inputs. The application must compare canonical command content, retain the original outcome and regenerate the same event IDs from the same committed history. Choose the canonical representation before freezing a disk format.

## 4.2 Prefixes and observations

Within one generation, observed application cannot exceed actual execution, which cannot exceed submission, which cannot exceed eligible committed work. A command producing several events still exposes one coherent state transition. A later read must see a consistent state satisfying its read barrier.

| History | Client result | Change to the event stream |
| --- | --- | --- |
| First execution with two events | Original result | Two consecutive IDs |
| Retry with the same identity and content | Same result | None |
| Identity reused for different content | Conflict | None |
| Silent command or Raft no-op | Domain result or no client reply | None |
| Proposed command displaced before commit | No success for the displaced command | None for that command |

## 4.3 Publication

The publisher may retry and deliver out of order. Consumers atomically apply and deduplicate by stream and event ID. An order-sensitive consumer buffers gaps or requests replay. Seeing the same ID with different content is an integrity failure.

Retain exact payloads until durable coverage is established. If event 52 is confirmed before 51, the contiguous covered prefix still ends at 50. After a crash the publisher may resend both. A stored counter of 52 cannot reconstruct either payload. The proposed reference path keeps the P0 consumer effect as the custody boundary until [D5](13-open-questions.md) changes it.

## 4.4 Expiration

As in the [keyspace example](09-service-histories.md), represent time-dependent changes with replicated inputs. Replay an expiration immediately before a renewal, then reverse those two inputs. Each history must reproduce its own outcome independently of machine wall time.
