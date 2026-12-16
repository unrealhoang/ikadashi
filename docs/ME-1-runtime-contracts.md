# ME-1 · Runtime contracts for totally ordered inputs

**Version 1.0 · 16 December 2026 · Specification baseline · Unverified**

One Raft group sequences all state-changing inputs for one deterministic in-memory service instance. ME-1 retains the name of the matching engine example that motivated these constraints. Other applications share the runtime when they meet the same temporal guarantees. This contract set defines one specialized runtime (Q15). A change to participant guarantees creates a distinct contract set. The contract identifiers and verification questions can be reused across sets.

**End-to-end requirement.** Every acknowledged execution must belong to one committed input history. A crash, retry, snapshot, or leadership change must preserve its logical result. Each output carries a stable sequential ID. The publisher provides at-least-once delivery. Each downstream consumer owns exactly-once execution of its effects.

## 1. Scope and interpretation

Assume crash-recovery replicas, network loss, duplication, delay, reordering, partitions, and detectable storage failures. Assume Raft safety, intact acknowledged durable data within the fault model, and deterministic application semantics. Exclude Byzantine behavior, cross-group atomicity, speculative application and lease reads.

“Must” specifies an observable obligation. Internal threads, queues, batching, persistence formats and scheduling mechanisms remain open. Eligibility permits work. Progress requires the fairness assumptions in §7.

### Time and identity

Invocation, admission, visibility, durability, completion and observation of completion are distinct events. An operation may finish without the coordinator learning that it finished. A crash can intervene at any boundary. A coordinator may act only on evidence it has observed or established by recovery.

| Domain | Identity and meaning |
|---|---|
| Runtime | A fresh incarnation distinguishes operations before and after restart. |
| Ready | A Ready number orders batches within one RawNode lifetime. |
| Storage | A write sequence identifies a logical transaction, including overwrites. |
| Raft | A log position and term identify an entry in a given group history. An uncommitted suffix may change. |
| Client | A stable client request ID identifies one logical command across retries. |
| Output | A stable output stream ID and sequential event number identify one logical event across all replicas. |

Never compare numbers from different domains without a mapping. A Ready can require no write. One storage flush may cover several Ready batches. A committed entry may produce zero, one or many events.

## 2. Consensus boundary

**R1 · Exclusive Ready.** Serialize mutations of a RawNode. After acquiring a Ready, honor its outstanding interval until a valid advancement. Admit no ordinary protocol mutations during this interval. Process all additional work returned by advancement, including LightReady when applicable.

**R2 · Visibility and durability.** Before asynchronous release, every corresponding update must be readable through Storage. Persistence acknowledgement through Ready r requires observed durability covering all writes required by every Ready through r. A later empty Ready inherits earlier outstanding dependencies. Preserve the immediate and persistence-dependent message classes supplied by Raft. Delay transport handoff of a deferred message until the required durable prefix is established.

**R3 · Application.** Only deliver committed entries made eligible by Raft. Never acknowledge application beyond the observed contiguous applied prefix or a correctly installed snapshot. Re-evaluate available work after acknowledgements. Apply committed configuration changes in order through Raft, retain compatible membership information for recovery and account for no-ops in applied progress. Neither changes the output event counter unless the deterministic application explicitly emits an event.

**R4 · Admission.** Before acquiring work, ensure the participant contract can be honored even under backpressure. A rejected write has no effect and cannot justify advancement. While a Ready remains outstanding, progress on its dependencies must remain possible.

## 3. Raft storage · Q1–Q4

| ID | Participant guarantee |
|---|---|
| S1 | Successful submission makes the whole logical mutation synchronously readable. Raft reads of the visible state never wait for an outstanding flush. |
| S2 | Per-group mutations have a total order. A transaction changes the visible state atomically and recovers atomically. This includes truncation, append and associated metadata changes. |
| S3 | Durability advances by contiguous transaction prefix. Physical batching is allowed. A later truncation may supersede an earlier durable entry. |
| S4 | Durability notifications are cumulative, monotone within an incarnation and truthful. Coalescing is allowed. Healthy progress eventually covers each durable transaction. |

Let V be the visible transaction prefix, D the actually durable prefix and K the known durable prefix. Within an incarnation, **0 ≤ K ≤ D ≤ V**. Recovery must equal folding a valid transaction prefix over the initial state. It includes every durable transaction in order and may reveal work whose acknowledgement was lost. The recovered prefix can exceed K. Recovery must establish compatible log, snapshot, HardState, membership and application history before service resumes.

## 4. Application and gateway · Q5–Q7, Q13, Q16, Q21

**A1 · Ordered execution.** Accept bounded, contiguous batches ahead of execution. Execute each group's inputs in committed order. Within a running generation, known applied ≤ actually applied ≤ submitted ≤ eligible. A later snapshot may replace a prefix through the installation contract.

**A2 · Atomic visibility.** A deterministic transition takes the prior state and one command to a new state and an ordered list of outputs. Completion establishes state visibility and availability of every result, including all events from a single command. Cumulative completion may coalesce progress signals only if individual results remain available or reconstructible.

**A3 · Replay.** Application state lives in memory. A compatible durable snapshot plus committed history must reconstruct state, outcomes and event identities. Preserve domain state, sequence counters, deduplication results, rule versions and any semantically relevant inputs. Replicate relevant time observations, expiry decisions and external inputs. Replaying history must not directly trigger uncontrolled external actions.

**G1 · Requests.** Return a definitive execution result only after the matching committed request has executed and its outcome is recoverable. Downstream acknowledgement is outside this response condition. Timeout means unknown outcome. A cancellation that changes application state is a separate command. Retrying the same request ID with identical content returns the original outcome without an additional logical execution or fresh event IDs. Reject conflicting reuse of that ID.

**G2 · Reads.** An authoritative read requires a valid Raft read barrier and a consistent application read at or beyond its index. Public feeds expose sequenced events. Monitoring may be stale.

## 5. Publication and consumption · Q17–Q20

**ID convention chosen for ME-1.** Sequential means contiguous within one stable output stream. Start at 1 and increment once per emitted event. The counter survives snapshots, failover and replay. A command producing no event consumes no number. This convention assumes one complete output stream per group. Filtered subscriptions need their own coverage semantics.

Services that emit no external events have no publication or consumer obligations. Their request outcomes and replay guarantees still apply.

**P1 · Publisher.** Deliver every committed, executed event at least once to the agreed downstream handoff under healthy progress. Stamp retries with the original ID and identical logical payload. The publisher may repeat deliveries. Sequential numbering describes logical order. Arrival order and exclusive publisher ownership are unnecessary for safety under this contract. No speculative or conflicting output may escape. A stale publisher may only repeat valid immutable history.

**P2 · Downstream.** Each consumer guarantees exactly one logical effect per stream and event ID. It must durably couple the effect and deduplication decision, or provide equivalent idempotency at the actual effect boundary. Where effects depend on order, apply only the next contiguous ID. A gap requires buffering or replay. An ID collision with different content is an integrity failure. A delivery receipt alone proves nothing about a consumer’s effect.

**P3 · Retention.** An event can be forgotten locally only when durable custody has transferred to a system responsible for redelivery or the required consumers have durably covered it. A cumulative acknowledgement covers a contiguous prefix. A later receipt cannot close an earlier gap. Until transfer, retain enough information to reproduce the exact outstanding payloads and IDs across any supported failover. Compaction and snapshot replacement must preserve both state recovery and output recovery.

**Example.** A command emits events 51 and 52. A consumer commits effect 51, then its acknowledgement is lost. After failover the publisher retries both. The consumer recognizes 51 and applies 52 once. A snapshot containing only the new application state and next ID 53 is insufficient if event 52 still requires redelivery and its payload cannot be reconstructed elsewhere.

## 6. Snapshot, transport and failure contracts

| ID | Temporal constraint |
|---|---|
| B1 · Q8 | Capture a consistent cut at an application boundary with bounded foreground work under the agreed load. Build concurrently against that immutable version. Validate and persist before using it as a recovery point. Include membership, request and sequence state. Preserve pending output recovery under P3. |
| B2 · Q9 | Fence new application submissions, drain prior mutations, revalidate the snapshot against current progress and reject obsolete cuts. Install exclusively. Every crash boundary must recover a coherent generation. Resume only after publication of a consistent cut. |
| T1 · Q10 | Ordinary Raft transport has bounded admission independent of remote progress. It may reject, lose, duplicate, delay or reorder messages. A congested peer must not block healthy peers. Preserve message contents and R2. |
| T2 · Q10 | Correlate snapshot transfers with their outcome. Report success or failure to Raft under the agreed transfer semantics. Expire stranded transfers under healthy scheduling. |
| F1 · Q11 | Cancellation gives no assurance of nonexecution. Ignore obsolete notifications. Drain or fence old physical writers before ownership transfer. Ignoring callbacks alone cannot prevent stale mutations. |
| F2 · Q12 | Retry only when state is well defined. Backpressure admission under saturation. Stop normal participation on ambiguous durability or inconsistent installation. Quarantine corrupted or divergent state. Preserve replay obligations through publisher outages. |

## 7. Timing and progress · Q14, Q22

Safety must survive arbitrary delay. Liveness assumes eventual stable leadership, quorum communication, fair scheduling, sufficient capacity and eventual completion or explicit failure of admitted participant work. Output delivery additionally assumes eventual downstream availability and fair retry. Unbounded outage with finite storage requires admission backpressure.

Logical ticks advance monotonically and continue under healthy conditions. Physical monotonic time drives scheduling and timeouts. Application time enters through A3. No safety proof may depend on a clock bound. A latency claim requires bounds on command size, event count, emitted bytes, outstanding work, snapshot capture, scheduling, storage and network delay.

**Parameters still open.** Numeric workload limits, tick behavior after stalls, retry retention horizon, and the precise durable handoff boundary require binding before claiming production timing or retention guarantees. The reference model assumes stable request identities for the entire modeled history.

## 8. Verification criteria

Treat Raft’s consensus safety as an assumption. Verify the coordinator’s obligations to Raft and composition with the other participants. A bounded model check establishes evidence within its bounds. A general proof requires inductive reasoning. Implementation conformance remains a separate obligation.

| Adversarial history | Required observation |
|---|---|
| Write pending, then empty Ready with a deferred response | No early response or persistence acknowledgement. |
| Flush succeeds, notification is lost, replica restarts | Recovery may include the write. An old callback cannot advance the new replica. |
| Uncommitted suffix changes at the same index | The earlier request cannot receive success from the replacement entry. |
| Apply finishes, leader fails before replying | Retry returns the same result and IDs. No duplicate logical order. |
| Two events from one command, partial acknowledgement, snapshot, compaction, failover | Every outstanding event remains recoverable. Each downstream effect occurs once. |
| Receipt for event 52 precedes 51 | Contiguous coverage remains at most 50 until 51 is covered. |
| Snapshot becomes stale while draining | Installation cannot roll back a newer applied prefix. |
| Publisher unavailable until capacity fills | Intake slows or stops while outstanding obligations remain recoverable. |

**First verification target.** Model one group, two leadership incarnations, one consumer, a command emitting two events, and a subsequent command emitting none. Split publication, downstream effect, acknowledgement, custody transfer, compaction and crash into independent actions. Include a negative test that permits compaction based solely on application state recovery. Expect a counterexample in which an unacknowledged event disappears. Then check P3 and establish eventual delivery under explicit fairness.

**Reference boundary.** The selected consensus interface is [raft-rs v0.7.0 RawNode](https://github.com/tikv/raft-rs/blob/v0.7.0/src/raw_node.rs) with its [Storage interface](https://github.com/tikv/raft-rs/blob/v0.7.0/src/storage.rs). ME-1 adds application and recovery obligations. The specification makes no claim that a particular implementation already satisfies them.
