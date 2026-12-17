# 06 · Runtime progress

## 6.1 Independent obligations

The current machine decides eligibility. The proposed host must also account for work handed off, work still outstanding and failures with an unknown outcome. Three situations expose the difference.

- A storage receipt arrives after visibility but before release. Preserve it and re-evaluate eligibility once the Ready becomes releasable. The current Coordinator supports this ordering even though the lower-level ReadyPrefix expects releases first.
- A peer queue fills. Allow ordinary message loss under T1. Keep processing other peers. A snapshot transfer needs a correlated outcome under T2.
- A request times out after commitment. Retire its waiter while preserving application and output obligations.

## 6.2 Admission and fairness

Bound each resource in its own units. Count staged bytes, deferred messages, outstanding application work, retained event bytes and snapshot working memory separately. The two-entry application window in P0 is a fixture bound. It says nothing about the bytes needed for a single command emitting thousands of events.

A blocked operation must leave its unblocking events serviceable. For example, if publishing stalls, admitting a new command can wait. Consumer confirmations and the storage receipts needed for recovery must still run. A restored image can already exceed today's limit. Recover its obligations, refuse discretionary intake and demonstrate a path back under budget. Never discard a pending event to restore a counter.

**Proposed experiment.** Saturate one resource at a time and then all together. Restore each dependency without admitting another client request. A pass requires every previously admitted obligation to progress under the stated healthy conditions, bounded additional allocation and continued participation by a healthy quorum. Capture the smallest stalled trace on failure.

## 6.3 Time and diagnostics

The [experimental host](../docs/participants.md#consensus-deadlines) exposes consensus deadlines through `poll_timeout` and `handle_timeout`. The executor supplies monotonic time and owns wake scheduling. Consensus decides how to service late deadlines.

Record logical ticks separately from elapsed wall time and application time. Compare burst, coalesced and bounded catch-up after a stall. Evaluate election churn, time to a valid read and queue recovery. A timeout never proves a failed write.

Record the blocked condition, group, incarnation, Ready range, visible and known durable transactions, eligible and observed application, snapshot generation and oldest output gap. Prefer these to a single queue length. An operator should be able to distinguish an unobserved flush from an application stall without reading customer payloads.
