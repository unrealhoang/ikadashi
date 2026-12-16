# 10 · Host integration scenarios

The scenarios specify the observable contract a host author should be able to implement. Existing Rust signatures are internal. The proposed first integration can use a private adapter and in-process transport.

## 10.1 Boot and admit

On an empty store require explicit bootstrap authority or a join procedure. An empty local directory alone is inadequate authority to create a cluster. On restart recover identity, membership and committed progress from the validated generation. Reject a mismatched group or incompatible format. Block ordinary traffic until the replay barrier is satisfied.

A gateway supplies the replication group, stable request identity and canonical command. Distinguish refusal before admission, an uncertain outcome after submission, an observed application result and a conflicting retry. Returning success requires recoverable execution. A consumer may still be offline.

## 10.2 Serve reads

Use a unique context for the authoritative read. Obtain a valid Raft barrier, wait for the observed application prefix and acquire a consistent view at or beyond that boundary. Do not answer an unresolved context from a different incarnation. Test a leadership change before the barrier and application lag after the barrier independently.

## 10.3 Change membership

The proposed first policy admits one active learner per group. Review this policy under [D6](13-open-questions.md). Catch-up evidence, promotion, joint transition if required, removal and completion are separate observations. Feed committed changes into Raft in order. Recover configuration together with applied progress. Reconcile the actual configuration on takeover before resuming a pending operation.

A membership request timing out cannot establish that the operation failed. Test loss of leadership at every committed transition and restart while joint. A removed node must not bootstrap itself from old files.

## 10.4 Stop and restart

Stop new intake, preserve pending outputs and fence writers before relinquishing ownership. A forced stop invokes [the recovery predicate](07-recovery.md). The next host must show that a delayed receipt or an old snapshot builder cannot advance or replace its state.

Only stabilize a public interface once the [reference histories](09-service-histories.md) run from a host outside the decision crate. Record which awkward parts were caused by the adapter and which were inherent participant guarantees.
