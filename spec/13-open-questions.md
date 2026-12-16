# 13 · Decision register

These entries are proposals for review. **Due** means a milestone cannot claim the relevant guarantee without an answer. It does not establish user priority. D identifiers distinguish these design decisions from ME-1's Q numbers. Keep IDs stable after resolution and link the decision, changed spec and evidence.

## Before M1

**D1 · What can we reserve before Ready?** P0 knows a command's output list in advance. A live follower may learn about entries only when it inspects a batch. Record information available before acquisition, after acquisition and on replay for a high-fan-out command. Compare conservative pre-reservation with bounded staging plus a guaranteed completion path. Reject any design that can strand a held Ready or discard committed work. Until resolved, fixture counts are test inputs only.

**D2 · Which real observations justify advancement?** Record storage visibility, Raft-delivered work, receipts, actual handoffs and acknowledgements for empty batches, coalescing and replacement. Compare host traces to R1–R4. Explicitly account for the gap between acknowledging Raft and sending. If the selected advancement path cannot express a required ordering, revise the adapter boundary before selecting an API.

## Before M2

**D3 · How does an incoming Ready cross the installation fence?** Drive a candidate that becomes stale while draining and one below the known committed suffix. Decide when a suffix can be retained and how a held Ready can reach installation without a circular wait. Keep the Rust full-cover restriction until evidence supports alternatives.

**D4 · What is the first durable backend and writer fence?** Compare candidates using [05](05-storage.md). Resume a paused writer after ownership transfer and introduce ambiguous flush errors. Require a valid recovery prefix and physical exclusion. Decide the supported failure model and versioned image contents before committing a format.

**D5 · What allows the last payload copy to be discarded?** Start with the consumer's atomic effect receipt used by P0. Lose the receipt, compact and switch leaders. Demonstrate recovery of the missing event and detect an acknowledgement gap. Any earlier handoff requires an explicit durable redelivery guarantee. Preserve at-least-once publication and downstream exactly-once effects.

## Before M3

**D6 · Which membership policy is supported?** Compare a single active learner policy with overlapping joins under an interrupted promotion. Specify founder authority, persisted identity, stale join behavior, removal and completion evidence. Select the smallest policy that permits recovery from a stranded change.

## Before M4

**D7 · What is the workload envelope?** Obtain user-selected bounds for input size, events per command, output bytes, client retries, outage duration, snapshot size and hardware. Sweep capture plus first mutation, startup above budget and clock stalls. Choose admission, catch-up and observability rules from measured bottlenecks. Do not promise a latency percentile before this decision.

**D8 · What is the verification claim?** Separate safety invariants, progress under fairness and experimental latency. Choose the first unbounded proof target by identifying which remaining assumption carries the greatest risk. A candidate is truthful cumulative persistence across empty batches. Record the abstraction map, proof obligations and reviewer before advertising a proven guarantee.

## Before M5

**D9 · How long is a retry valid?** Model a retry arriving after the proposed retention horizon, including a conflicting payload. Determine what clients must retain and what happens when a result is unavailable. Until approved, preserve results for the whole modeled history. Measure the memory cost in M4. Move this decision earlier if bounded retention becomes necessary for that gate.

**D10 · Which surfaces are stable?** Inventory every type or record used by an external host. Test an older snapshot and command stream against the candidate release. Document forward and backward compatibility, migration and rejection behavior. Keep publishing disabled until reviewed.

## Prior observations

The [first retrospective](../docs/ready-prefix-review.md) raised receipt timing, stale epochs, capacity, admission and partial handoff. [P0](../docs/p0-review.md) exercises a receipt before release and rejects selected stale callbacks. It leaves live admission and handoff to D1–D2, writer exclusion to D4, retention to D9 and snapshot copy cost to D7. A tested local guard does not settle its physical counterpart.
