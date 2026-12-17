# RFC 0001 · Experimental participant boundary

**Status** · Proposed for review. Internal interfaces only. Relates to D1, D2 and D10.

## Decision under test

Can an application author implement a deterministic service without precomputing its outputs or depending on a Raft library? Put the [trial host](../docs/participants.md) in an unpublished rank-one crate above the machine. The simulator and the runtime remain independent. The service author supplies state transitions and queries. A host author supplies consensus, storage and transport.

## Alternatives and evidence

Keeping everything in the simulation tests preserves freedom but gives the running example no shared host. Moving I/O types into the decision crate would introduce executor and transport concerns at rank zero. A separate workspace member lets the KV service and the event-producing test exercise one host. It depends on the machine and sans-io-time with default features disabled. Consensus advertises absolute deadlines. The executor chooses a time source, so the participant boundary needs no Clock trait. The layer check rejects a simulator dependency.

The visibility-as-durability mutation exposed premature sends and early results. The actual driver waits for the storage receipt. The same tests should run with a future live adapter. Revisit the split if real asynchronous work cannot be driven without bypassing the evidence boundary.

## Timing experiment

Forwarding every wake to consensus let a canceled timer rearm itself and allowed an older timestamp to rewind a schedule. The host now compares the supplied timestamp to the last sample and current deadline. The tests exercise both failures with synthetic time. Live Raft catch-up after stalls remains open under [D13](../spec/13-backlog.md#d13).

## Compatibility

No stable Rust API or persisted representation is proposed. The crate is removable without changing ME-1. Review the [participant observations](../docs/reviews/participants-review.md) and [decision backlog](../spec/13-backlog.md) before committing to a public interface.
