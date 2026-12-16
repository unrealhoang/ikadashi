# 01 · The goal

## 1.1 One complete input order per replication group

Ikadashi is a Rust runtime for deterministic in-memory services whose state depends on the order of inputs. A Redis-like data structure server, a replicated scheduler and a matching engine can all use the same runtime when their participants satisfy [ME-1](../docs/ME-1-runtime-contracts.md).

For each group, Raft chooses a total order for committed inputs. Every replica applies a prefix of that order. Given the same starting state and prefix, replicas must agree on logical state, request outcomes and any generated events. Concurrent submissions may be ordered either way. Network arrival times do not define the sequence. Separate groups have independent histories.

Every input that can change the outcome belongs in the history, including relevant clock readings and external decisions. The application supplies deterministic transitions. The runtime coordinates durability, ordered application, replies and recovery. A service may emit zero events throughout its lifetime.

The proposed first release is a library and runnable host that reproduce the [service histories](09-service-histories.md) under controlled faults on a documented durable backend.

## 1.2 Success criteria

- Every definitive response agrees with deterministic execution of the committed history. Replacement of a proposed suffix cannot misdirect a reply.
- A valid recovery can reconstruct acknowledged results and pending output payloads. Every trusted storage or consumer receipt has a documented source.
- With a healthy quorum and recovering participants, admitted obligations drain under stated scheduling and workload assumptions.
- An integrator can reproduce the failure history using documented tools without inspecting the coordinator's private state.

## 1.3 Boundaries

Raft supplies consensus. The application supplies domain rules, deterministic inputs and result semantics. Downstream consumers supply exactly-once effects. The publisher retries stable event IDs. The scope excludes speculative application, lease reads, cross-group transactions, Byzantine recovery and Multi-Raft scheduling.

P0 demonstrates decisions on synthetic histories. Calling the result production-ready would require independent operational qualification, a workload envelope and evidence for real failure domains. No throughput or latency target is established yet.

## 1.4 Design rule

When two proposed hosts require incompatible timing guarantees, write down the differing histories. Keep them as separate contract sets unless a reviewed change can preserve all observable ME-1 outcomes. Reuse the verification method before generalizing any Rust interface.
