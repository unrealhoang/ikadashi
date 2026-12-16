# 03 · Raft boundary

Reference interfaces are [RawNode](https://github.com/tikv/raft-rs/blob/v0.7.0/src/raw_node.rs) and [Storage](https://github.com/tikv/raft-rs/blob/v0.7.0/src/storage.rs) at the ME-1 baseline. The proposed M1 experiment determines what the host must retain. The existing fixture does not establish the real call sequence.

## 3.1 Evidence required by R1–R4

| Host action | Evidence required | Witness of a violation |
| --- | --- | --- |
| Acquire Ready | No outstanding batch and a workable admission reservation | The only storage path blocks waiting for a transition excluded by the held Ready |
| Send immediate messages | Raft placed them in the immediate class | Host infers eligibility solely from the current role |
| Release asynchronously | Every staged mutation reads back through Storage, including replacement and metadata | A subsequent Raft read sees the overwritten suffix |
| Acknowledge through r or hand off deferred messages | Known durable transactions cover every dependency through r in the current incarnation | An empty batch bypasses a pending write |
| Advance application | Contiguous observed application or valid snapshot installation | Submission alone moves the applied position |
| Resume protocol input | Outstanding Ready returned, recovery and installation barriers satisfied | A proposal enters during an exclusive interval |

Use Raft-delivered committed entries. Account for additional work returned by the chosen advancement path, including LightReady where applicable. Recheck for newly enabled work after persistence, application and configuration changes. A no-op advances application without consuming an output event number.

## 3.2 First experiment · a real follower

Drive a fixed group with a deterministic transport. Deliver a valid append to a follower, make its entries readable and hold the durability notification. Record externally eligible sends, storage reads and the leader's observed responses. Permit another input only after release. Release the receipt and run until quiescent. Repeat with coalesced receipts and a notification between visibility and release.

The follower must never acknowledge success externally before the required durable evidence. Once the evidence arrives and transport is healthy, progress must resume. Include an immediate-message case so a driver that blocks all traffic cannot pass. Keep the empty-Ready synthetic control even if this version of raft-rs emits a different batch partition.

## 3.3 Two open boundaries

- **Admission before inspection.** The fixture accepts an output estimate at acquisition. Investigate whether the live host can derive a safe bound before inspecting Ready. Record which information is available at proposal, replication and replay. See [D1](13-open-questions.md).
- **Incoming snapshots.** A snapshot may arrive inside the very Ready whose release it constrains. The current standalone drain guard requires the ordinary step gate to be open. Exercise this history before committing to a snapshot API. See [D3](13-open-questions.md).
