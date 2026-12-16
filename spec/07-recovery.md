# 07 · Recovery and snapshots

## 7.1 Recovery predicate

A restart is admissible when the host has excluded obsolete physical writers and validated one compatible history. That history needs a snapshot or initial state, membership at the cut, a compatible suffix including term information, persistent Raft metadata and evidence for the committed replay boundary. Replay only the established committed portion. Preserve any valid uncommitted suffix for Raft.

Rebuild application state, request outcomes, last event ID, coverage and outstanding payloads. Preserve identity across replays while allocating fresh local operation identities. Reject service if any prerequisite is ambiguous. The current machine accepts a supplied image and commit boundary. Proving their provenance belongs to the host.

## 7.2 Local capture and trim

1. Capture a consistent state at an observed application boundary, including outstanding outputs.
2. Allow later commands to execute while building and validating the cut. Benchmark the next mutation too. P0 shares an Arc and may copy on that mutation.
3. Publish a recoverable image and compatible metadata. Only then may the host remove data whose state and output obligations are covered.
4. Reopen after failures before publication, after publication but before trimming, and after trimming. Compare all three outcomes with uninterrupted execution.

Custody evidence may lag. Conservative replay of the same immutable event is safe under P2. Omitting an uncovered payload is a loss even when the application state matches.

## 7.3 Incoming cut

Validate identity, integrity and membership before trust. Fence new submissions, drain prior mutations, then recheck freshness. If local progress overtook the cut, reject it and reopen the old generation. Otherwise publish one recoverable generation and restart with fresh local identities. A failed switch must leave a coherent predecessor or successor.

The [Composition model](me1/Composition.tla) retains a committed suffix across installation. The [Rust fixture](../crates/ikadashi-machine/src/coordination.rs) conservatively requires a peer cut covering the eligible commit before journal replacement. A cut below the committed boundary is a discriminating test. The two projections alone cannot establish equivalent behavior. Resolve [D3](13-open-questions.md) before accepting remote images in the live driver.

## 7.4 Crash matrix

| Interrupt here | What the recovery oracle must see |
| --- | --- |
| After execution, before response | Retrying returns the original result with the same event IDs. |
| After consumer effect, before acknowledgement | Retransmission cannot duplicate the effect. |
| During manifest replacement | No mix of old membership and new application state. |
| After ownership transfer, before the old writer exits | A late write cannot replace the active generation. |
| With more pending events than the new budget | All obligations are reconstructible and can drain before intake resumes. |
