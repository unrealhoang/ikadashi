# 08 · Verification and conformance

## 8.1 What the baseline supports

Run `cargo xtask ci`. The [P0 review](../docs/reviews/p0-review.md) gives exact bounds and the [TLC runner](../xtask/src/tlc.rs) pairs each negative control with its expected invariant. A parser error or an unrelated violation cannot substitute for the expected counterexample.

| Claim | Existing evidence | Remaining experiment |
| --- | --- | --- |
| R1–R4, S1–S4 | [ReadyPrefix](me1/ReadyPrefix.tla) and [2,059 synthetic histories](../crates/ikadashi-sim/tests/ready_prefix.rs) | Real Raft reads during a stalled flush and storage failure cuts |
| A1–A3, G1 | [Replacement](me1/Replacement.tla) and [P0 histories](../crates/ikadashi-sim/tests/p0.rs) | Replaced proposal on a live leader change and order-dependent results from actual inputs |
| P1–P3 | [Publication](me1/Publication.tla) and gap, retry and outage histories | Kill and restart the independent consumer after its effect commits |
| B1–B2, F1–F2 | [Composition](me1/Composition.tla) and simulated image switches | Physical exclusion, interrupted publication, conflicting incoming cut |
| G2, T1–T2, membership and progress | Participant assumptions and partial bounded progress properties | Quorum read history, transfer failure, reconfiguration and fair drainage |

TLC explores finite instances. The combined model checks safety. Selected smaller models check progress under weak fairness. Terminal stuttering is allowed. The Rust histories exercise concrete decisions on selected inputs. None of these establishes unbounded progress or code refinement.

## 8.2 Proposed common oracle

Record external commands, chosen faults, handoffs, receipts and observable outcomes. Reconstruct committed order independently of coordinator counters. Compare reply identity, application state, event IDs, payloads and effect counts with a serial reference execution. Permit any valid batching, duplicate delivery and delay. At a crash, allow any consistent unreported durable suffix. After stabilization require all covered work to converge.

Keep schedule choices replayable. A failure report contains the seed or exact history, build revision, fault point, observed prefix and first divergence. Minimize the trace before changing the implementation. A new guarantee should have a negative control that breaks it for the intended reason.

## 8.3 Formal work alongside integration

1. Map concrete host events to abstract transitions. Identify internal steps that leave abstract state unchanged. Start with release, durable observation and deferred send.
2. Check traces against the permitted abstract histories. Where a model permits alternatives, compare observable predicates rather than requiring identical internal transitions.
3. State an inductive invariant for each claimed unbounded property. Check initialization and preservation under every action, including recovery. Track fairness premises separately.
4. Report each result as tested, bounded, proved or assumed, with an artifact. An unbounded proof needs a checkable argument and a separate correspondence argument for Rust. Its scope is [D8](13-backlog.md#d8).

## 8.4 Review record

For each exit gate, attach the command, revision, environment, bounds, negative control, actual results and limitations. Record newly discovered scenarios for user review under [CONTRIBUTING](../CONTRIBUTING.md). A green build for existing tests cannot close a proposed gate whose experiment has yet to be written.
