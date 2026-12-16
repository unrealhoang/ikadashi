# 01 · The goal

## 1.1 A result that survives a change of leader

A client places an order. The engine executes two fills and the connection drops before the client sees the reply. Another replica takes over. Retrying the same request must recover the original result. A consumer that missed the second fill must still be able to obtain it. A consumer that applied the first fill must never apply it twice.

The proposed first release is a Rust library and a runnable reference host for **one Raft group sequencing one market**. It should make that history reproducible under controlled faults and on a documented durable backend. The host supplies participants meeting [ME-1](../docs/ME-1-runtime-contracts.md). The contract set stays fixed for this runtime.

## 1.2 Success criteria

- Every definitive response agrees with deterministic execution of the committed history. Replacement of a proposed suffix cannot misdirect a reply.
- A valid recovery can reconstruct acknowledged results and pending output payloads. Every trusted storage or consumer receipt has a documented source.
- With a healthy quorum and recovering participants, admitted obligations drain under stated scheduling and workload assumptions.
- An integrator can reproduce the failure history using documented tools without inspecting the coordinator's private state.

## 1.3 Boundaries

Raft supplies consensus. The application supplies matching rules, deterministic inputs and result semantics. Downstream consumers supply exactly-once effects. The publisher retries stable event IDs. No speculative trades, lease reads, cross-market transactions, Byzantine recovery, Multi-Raft scheduler or exchange deployment belong to this release.

P0 demonstrates decisions on synthetic histories. Calling the result production-ready would require independent operational qualification, a workload envelope and evidence for real failure domains. No throughput or latency target is established yet.

## 1.4 Design rule

When two proposed hosts require incompatible timing guarantees, write down the differing histories. Keep them as separate contract sets unless a reviewed change can preserve all observable ME-1 outcomes. Reuse the verification method before generalizing any Rust interface.
