# 11 · Milestones and acceptance

**Current position.** M0 records the P0 baseline merged in [#3](https://github.com/unrealhoang/ikadashi/pull/3). M1 has merged experimental evidence. M1.5 connects that experiment to the generic runtime. M2–M5 remain proposed. The earlier P1 concerns remain membership and general liveness. M3 targets membership and M4 targets progress. The numbering below tracks delivery dependencies separately from verification priorities.

| Gate | Deliverable | Requires | Decisions due |
| --- | --- | --- | --- |
| M0 · merged | Synthetic decisions and bounded models | ME-1 | [P0 observations](../docs/reviews/p0-review.md) carried forward |
| M1 · experiment merged | Real Raft with controlled I/O | M0 | D1, D2 |
| M1.5 | Three-voter KV through the generic runtime | M1 | D1, D2 evidence |
| M2 | Recoverable local replica and snapshot transfer | M1.5 | D3, D4, D5 |
| M3 | Reconfigurable cluster and authoritative reads | M2 | D6 |
| M4 | Progress under overload and recovery | M3 | D7, D8 |
| M5 | Service integration and release evidence | M4 | D9, D10 |

[Decision backlog](13-backlog.md) · [Verification rules](08-testing.md) · [Dependency boundaries](12-package-layout.md)

A gate closes when its experiment is reproducible on a named revision and the user accepts the evidence and limitations. Earlier gates remain regression checks. Independent experiments can run ahead when they inform an expensive decision. A successful experiment alone does not freeze an interface.

## M0 · Decisions under synthetic participants

**Evidence already merged.** Two Rust integration suites exercise 12 tests. Four finite TLA+ models and eleven negative configurations check selected safety and progress claims. See [P0 review](../docs/reviews/p0-review.md) for scope. Reproduce with `cargo xtask ci`. No real storage, transport or consensus execution is implied.

## M1 · Put a real RawNode behind the tests

[M1 experiment, trace and D1/D2 findings](../docs/reviews/m1-review.md) · pending review

**Question.** Can the host obtain all the evidence the machine assumes while continuing to drive Raft?

1. Record a follower append with synchronous visibility and withheld durability using [the boundary experiment](03-raft-boundary.md). Exercise empty batches synthetically if needed. Compare early sends and cumulative acknowledgements with the existing oracle.
2. Drive a fixed three-voter group with controlled ticks and transport. Capture real proposals, a leader change, suffix replacement, no-ops and application acknowledgements. Include additional advancement output for every supported path.
3. Saturate storage admission. Establish which bound must be known before acquisition and prove a held Ready can resume. Keep memory storage and transport private to the experiment.

**Exit.** A replayable run shows a quorum can commit with one isolated follower. In the delayed-flush trial a connected follower withholds any success that depends on unobserved persistence. After healing, all replicas agree on the committed prefix. A replaced request never receives its successor's result. Deliberately releasing one deferred response early fails the test. Include a trace of how the host maps actual Raft output to machine inputs.

**First reviewable change.** Step 1 alone, with trace, counterexample and D1/D2 findings. Defer a public host trait and the disk choice.

## M1.5 · Exercise the runtime with real consensus

[Integration evidence and review questions](../docs/reviews/m15-review.md)

**Question.** Can three copies of the same runtime coordinate real voters and the unchanged KV application using the participant interfaces?

**Exit.** Elect from supplied time, replicate a SET with one connected follower waiting for durability, then verify quorum reads and follower catch-up. Isolate the leader, replace its uncommitted suffix, heal and retry a previously executed request. Check the applied logs, client outcomes and repeatability of the failover trace. Demonstrate that an early append acknowledgement fails the experiment. Keep the adapter private pending review.

## M2 · Recover a replica on disk

**Question.** Does the persistence contract survive loss of the process and transfer of ownership?

Run [the storage suite](05-storage.md) on memory and one selected durable store. Add child-process kills around append, flush, vote, snapshot publication, trim and restore. Exercise the incoming Ready drain, including an image overtaken during drain. Hold an old writer across a handover. Include replay with missing consumer receipts.

**Exit.** At every declared cut, a fresh process either reconstructs a permitted history with identical outstanding payloads or refuses an invalid image before service. Every valid cut must reopen. No acknowledged write disappears. A resumed old writer fails to change the current generation. A deliberately incomplete cut loses a required payload and fails the oracle. Publish the actual crash model and exceptions.

## M3 · Membership and reads across leadership changes

**Question.** Can the group change voters without losing the authority to answer a client?

Exercise explicit bootstrap, restart, join, learner catch-up, promotion, leadership transfer and removal. Interrupt after each committed configuration change, including joint consensus. Drive reads before and after step-down and while application lags. See [host scenarios](10-integration.md).

**Exit.** In every supported history the recovered configuration matches the committed transition history. A surviving quorum can complete the requested change after stabilization. A removed replica cannot create a new cluster implicitly. A read history checker finds a valid serialization respecting completed writes and real-time precedence. Returning a value below the public read barrier must fail the suite.

## M4 · Progress under declared limits

**Question.** Which conditions guarantee eventual progress, and what fits within the agreed resource budget?

Extend the model with finite queues and fairness for enabled completion paths. Withhold storage, transport and consumer progress independently and together. Restore under load, including with retained obligations exceeding normal admission. Measure copy cost after capture, tick lag, election churn, throughput, tail latency and peak memory. Include a command with many outputs. Record hardware, workload, durations, distributions and all queue limits.

**Exit.** On the agreed envelope each admitted operation resolves or reports its permitted failure, queues drain after dependencies recover, no gap loses an output and measured bounds hold. Removing the completion path exposes a reproducible stall. Report model bounds separately from measured performance and any proved properties. Without agreed thresholds this gate stays open.

## M5 · Qualify the reference integration

**Question.** Can another host author reproduce the advertised guarantees from a clean checkout?

Run the [service histories](09-service-histories.md) through the same host. Exercise a reply-only register and a Redis-like list service with a durable downstream consumer without changing the coordinator. Document startup, retry, recovery, shutdown, upgrade compatibility and unsupported deployment conditions. Review the smallest interface used across that boundary.

**Exit.** A clean run executes both histories across compaction, restart and failover, with a lost consumer acknowledgement in the event-producing case. Compare applied prefixes, replies, logical events by ID and consumer effects against a serial oracle. Swapping concurrent inputs on one replica must be detected even when the final state matches. Attach all earlier gate results, the compatibility decision and a claim-by-claim evidence summary. Packaging and publishing remain separate approvals.
