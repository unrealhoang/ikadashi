# 13 · Decision backlog

This is the single list of deferred decisions. All entries are open and unprioritized. Reviews preserve observations at the time of each experiment. **Due** means a milestone cannot claim the relevant guarantee without an answer. It does not establish user priority. D identifiers distinguish these design decisions from ME-1's Q numbers. Keep IDs stable after resolution and link the decision, changed spec and evidence.

| Gate | Decisions |
| --- | --- |
| M1 and M1.5 | [D1 Admission](#d1) · [D2 Advancement and handoff](#d2) |
| M2 | [D3 Snapshot installation](#d3) · [D4 Storage and fencing](#d4) · [D5 Event custody](#d5) |
| M3 | [D6 Membership](#d6) |
| M4 | [D7 Workload limits](#d7) · [D8 Verification claims](#d8) |
| M5 | [D9 Retry retention](#d9) · [D10 Compatibility](#d10) |
| Unassigned | [D11 Pending reads](#d11) · [D12 Slow participants](#d12) · [D13 Missed ticks](#d13) |

## M1 and M1.5 · Admission and advancement

<a id="d1"></a>

### D1 · What can we reserve before Ready?

P0 knows a command's output list in advance. A live follower may learn about entries only when it inspects a batch. Record information available before acquisition, after acquisition and on replay for a high-fan-out command. Compare conservative pre-reservation with bounded staging plus a guaranteed completion path. Reject any design that can strand a held Ready or discard committed work. Until resolved, fixture counts are test inputs only.

Include stalled storage, commit-only work, byte limits for queued messages and recovery above budget. Compare limiting one command with incremental execution that can recover its outputs.

**Context** · [Ready prefix](../docs/reviews/ready-prefix-review.md#observations-awaiting-user-review) · [P0](../docs/reviews/p0-review.md#interpretation-and-observations-for-review) · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1](../docs/reviews/m1-review.md#d1--admission-in-these-schedules) · [M1.5](../docs/reviews/m15-review.md#open-observations-for-review)

<a id="d2"></a>

### D2 · Which real observations justify advancement?

Record storage visibility, Raft-delivered work, receipts, actual handoffs and acknowledgements for empty batches, coalescing and replacement. Compare host traces to R1–R4. Explicitly account for the gap between acknowledging Raft and sending. If the selected advancement path cannot express a required ordering, revise the adapter boundary before selecting an API.

P0 covers receipts racing release and selected stale callbacks. Check where the live host retains early receipts, validates incarnations and records the last dependency of a multi-transaction Ready. Inject failed admission and a crash after acknowledgement but before transport handoff.

**Context** · [Ready prefix](../docs/reviews/ready-prefix-review.md#observations-awaiting-user-review) · [P0](../docs/reviews/p0-review.md#evidence-by-obligation) · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1](../docs/reviews/m1-review.md#d2--mapping-the-observations) · [M1.5](../docs/reviews/m15-review.md#open-observations-for-review)

## Before M2

<a id="d3"></a>

### D3 · How does an incoming Ready cross the installation fence?

Drive a candidate that becomes stale while draining and one below the known committed suffix. Decide when a suffix can be retained and how a held Ready can reach installation without a circular wait. Keep the Rust full-cover restriction until evidence supports alternatives.

Exercise both incoming snapshot installation and interrupted transfer with the live adapter.

**Context** · [P0](../docs/reviews/p0-review.md#evidence-by-obligation) · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [Installation](07-recovery.md)

<a id="d4"></a>

### D4 · What is the first durable backend and writer fence?

Compare candidates using [05](05-storage.md). Resume a paused writer after ownership transfer and introduce ambiguous flush errors. Require a valid recovery prefix and physical exclusion. Decide the supported failure model and versioned image contents before committing a format.

Separate stale callback rejection from physical writer exclusion. Validate stream identity, codec, recovery admission and atomic generation switch.

**Context** · [Ready prefix](../docs/reviews/ready-prefix-review.md#observations-awaiting-user-review) · [P0](../docs/reviews/p0-review.md#interpretation-and-observations-for-review) · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1](../docs/reviews/m1-review.md#observations-for-review)

<a id="d5"></a>

### D5 · What allows the last payload copy to be discarded?

Start with the consumer's atomic effect receipt used by P0. Lose the receipt, compact and switch leaders. Demonstrate recovery of the missing event and detect an acknowledgement gap. Any earlier handoff requires an explicit durable redelivery guarantee. Preserve at-least-once publication and downstream exactly-once effects.

**Context** · [P0](../docs/reviews/p0-review.md#evidence-by-obligation) · [Participants](../docs/reviews/participants-review.md#observations-for-review)

## Before M3

<a id="d6"></a>

### D6 · Which membership policy is supported?

Compare a single active learner policy with overlapping joins under an interrupted promotion. Specify founder authority, persisted identity, stale join behavior, removal and completion evidence. Select the smallest policy that permits recovery from a stranded change.

Run configuration changes through the adapter, including committed changes delivered without a new write.

**Context** · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [Membership](10-integration.md)

## Before M4

<a id="d7"></a>

### D7 · What is the workload envelope?

Obtain user-selected bounds for input size, events per command, output bytes, client retries, outage duration, snapshot size and hardware. Sweep capture plus first mutation, startup above budget and clock stalls. Choose admission, catch-up and observability rules from measured bottlenecks. Do not promise a latency percentile before this decision.

Measure the copy on the first mutation after capture, recovery above budget and transport backlog in bytes. Coordinate with D1, D11–D13.

**Context** · [P0](../docs/reviews/p0-review.md#interpretation-and-observations-for-review) · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1](../docs/reviews/m1-review.md#observations-for-review) · [M1.5](../docs/reviews/m15-review.md#open-observations-for-review)

<a id="d8"></a>

### D8 · What is the verification claim?

Separate safety invariants, progress under fairness and experimental latency. Choose the first unbounded proof target by identifying which remaining assumption carries the greatest risk. A candidate is truthful cumulative persistence across empty batches. Record the abstraction map, proof obligations and reviewer before advertising a proven guarantee.

**Context** · [Ready prefix](../docs/reviews/ready-prefix-review.md#observations-awaiting-user-review) · [P0](../docs/reviews/p0-review.md#evidence-by-obligation) · [M1](../docs/reviews/m1-review.md#observations-for-review) · [M1.5](../docs/reviews/m15-review.md#reproduce) · [Verification](08-testing.md)

## Before M5

<a id="d9"></a>

### D9 · How long is a retry valid?

Model a retry arriving after the proposed retention horizon, including a conflicting payload. Determine what clients must retain and what happens when a result is unavailable. Until approved, preserve results for the whole modeled history. Measure the memory cost in M4. Move this decision earlier if bounded retention becomes necessary for that gate.

**Context** · [P0](../docs/reviews/p0-review.md#interpretation-and-observations-for-review) · [Participants](../docs/reviews/participants-review.md#observations-for-review)

<a id="d10"></a>

### D10 · Which surfaces are stable?

Inventory every type or record used by an external host. Test an older snapshot and command stream against the candidate release. Document forward and backward compatibility, migration and rejection behavior. Keep publishing disabled until reviewed.

**Context** · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1](../docs/reviews/m1-review.md#observations-for-review) · [RFC 0001](../rfcs/0001-participant-boundary.md)

## Awaiting milestone assignment

<a id="d11"></a>

### D11 · Who bounds and cancels pending reads?

An isolated leader may keep GETs pending indefinitely. The M1.5 adapter drops its barriers on demotion, which requires learning a newer term. Exercise a long partition with repeated reads, client cancellation and late ReadIndex responses. Decide where to limit outstanding contexts, retire abandoned requests and signal retries while preventing stale replies.

**Context** · [Participants](../docs/reviews/participants-review.md#observations-for-review) · [M1.5](../docs/reviews/m15-review.md#open-observations-for-review)

<a id="d12"></a>

### D12 · When should application or publication run asynchronously?

Stall application and the head of the publication queue independently. Measure Raft progress, client completion and retained bytes in each case. Decide whether either participant needs an asynchronous interface while preserving ordered results and durable custody.

**Context** · [Participants](../docs/reviews/participants-review.md#observations-for-review)

<a id="d13"></a>

### D13 · How should consensus catch up after a clock stall?

M1.5 wakes on each deadline. Compare replaying missed ticks, bounding catch-up and rearming from the observed time after long pauses. Check elections and other participants' progress with delayed, canceled and backward wake samples. Keep the clock outside consensus and the catch-up policy inside the adapter.

**Context** · [M1.5](../docs/reviews/m15-review.md#reproduce) · [Timing experiment](../rfcs/0001-participant-boundary.md#timing-experiment)
