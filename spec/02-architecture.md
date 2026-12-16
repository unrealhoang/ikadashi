# 02 · Architecture and ownership

## 2.1 Current boundary

The [decision machine](../crates/ikadashi-machine/src/coordination.rs) consumes evidence for a single stream and incarnation. Its caller serializes transitions. The [simulation adapter](../crates/ikadashi-sim/tests/support/mod.rs) stands in for the host. Today the application fixture supplies predetermined outputs and the machine keeps an in-memory image. There is no live consensus driver.

## 2.2 Proposed host responsibilities

| Participant | Evidence supplied | Decision or action it owns |
| --- | --- | --- |
| Raft | Ready batches, committed entries, read barriers, membership | Election, replication and commitment |
| Storage | Readable transaction, cumulative durable receipt, valid recovery image | Ordered mutation, physical persistence and writer exclusion |
| Machine | Eligibility, observed progress and retained obligations | Decide when each effect is allowed |
| Host | Incarnation, resource reservation and observed handoff | Invoke Raft and participants, account for performed effects, route completions |
| Application | Ordered result and immutable cut | Execute deterministic commands and expose consistent reads |
| Transport | Admission, failure and snapshot-transfer outcome | Bound buffering and isolate peers |
| Publisher and consumer | Event identity, immutable payload and custody evidence | Retry delivery and atomically deduplicate at the effect boundary |

## 2.3 Knowledge and ownership

A decision that an effect is eligible does not establish that anyone performed it. A disk may finish flushing before a receipt arrives. An acknowledgement can be lost after an external effect commits. Preserve these gaps in tests. Reconstruct obligations from durable evidence when the host changes incarnation.

The host may overlap writes, earlier application and unrelated network traffic. It must impose a single order on mutations of the same RawNode. No thread count, actor topology, channel type or async executor follows from that requirement.

## 2.4 Failure units

A client timeout closes a waiter. A leadership loss changes which requests can be admitted. A restart changes the incarnation and invalidates local completion identities. These events are independent. Treating them as a single cancellation would let a timeout discard a committed result or let a stale writer replace a recovery image.
