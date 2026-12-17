# Ready persistence · first review

[Decision backlog](../../spec/13-backlog.md) · [D1](../../spec/13-backlog.md#d1) · [D2](../../spec/13-backlog.md#d2) · [D4](../../spec/13-backlog.md#d4) · [D8](../../spec/13-backlog.md#d8)

**Question.** Given a sequence of released Ready batches and observed durable prefixes, which batches may Raft acknowledge and which deferred messages may leave?

**Decision.** Test directly. [ME-1 R2 and S1–S4](../ME-1-runtime-contracts.md) already determine the observable answer. A batch is eligible when all writes through it are known durable. An empty batch inherits the last write. The TLA+ model permits a caller to act on any eligible prefix. The Rust decision exposes the greatest eligible prefix and leaves scheduling to the caller.

**Evidence.** A deliberately broken version made empty batches eligible immediately. The integration test observed Ready 2 while write 1 was still outstanding. The corrected implementation produced the expected sequence 0, 0, 0, 2, 3 for write, empty, write, receipt 1, receipt 2. A second test enumerates 2,059 histories including the empty history, up to five releases with zero or one write apiece and all strictly increasing cumulative receipts. It scans history independently of the machine's pending ranges. This checks a projection of the model, without exercising a live RawNode.

## Observations awaiting user review

These are unprioritized. For each, decide whether the scenario warrants a new test or an experiment and what boundary it would change.

| Scenario | Consequence | Design question |
| --- | --- | --- |
| A receipt races the release that introduced its write. | A receipt observed too early can be forgotten. | Should the caller serialize release and receipt or should the machine retain a watermark? |
| An earlier runtime reports completion after restart with reused IDs. | A stale receipt can release unrelated work. | Where should incarnation validation live? |
| Storage stalls while new writes keep arriving. | Pending ranges and deferred messages can accumulate. | Which participant reserves capacity before acquiring Ready? |
| One Ready spans several storage transactions or a write fails admission. | The adapter must supply a truthful final dependency and cannot advance on rejection. | What storage evidence should the adapter require? |
| A caller acknowledges Raft and then fails during message handoff. | Eligibility alone does not record which side effects ran. | Which observable contract should a real raft-rs integration test exercise? |
