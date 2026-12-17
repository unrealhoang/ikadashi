# Ikadashi project plan

**Baseline** · [P0 merged in #3](https://github.com/unrealhoang/ikadashi/pull/3) · 17 December 2026

Ikadashi decides when a Raft replica may release work to storage, transport, an in-memory application and any output publisher. The central question is what evidence makes each action safe. For instance, a follower may read a newly staged entry while it still owes a flush before sending a successful acknowledgement.

## How to use this plan

[ME-1](../docs/ME-1-runtime-contracts.md) defines required behavior. The [P0 review](../docs/reviews/p0-review.md) records what was tested at merge. These chapters explain how to close the remaining gaps. **Current** refers to that baseline. **Proposed** covers all future milestones, experiments and package boundaries. A proposal becomes a decision through review. The contracts take precedence over an example or proposed design.

| Read | Question |
| --- | --- |
| [01 · Goal](01-the-goal.md) | Which in-memory services can use Ikadashi? |
| [02 · Architecture](02-architecture.md) | Which participant owns each decision? |
| [03 · Raft boundary](03-raft-boundary.md) | Which observations justify each Raft call? |
| [04 · Application state](04-application-state.md) | What must replay reproduce? |
| [05 · Storage](05-storage.md) | What must a storage implementation prove? |
| [06 · Runtime](06-runtime.md) | How can the group make progress under pressure? |
| [07 · Recovery](07-recovery.md) | What survives a crash or a snapshot switch? |
| [08 · Testing](08-testing.md) | What evidence supports each claim? |
| [09 · Service histories](09-service-histories.md) | How do we detect input reordering and lost effects? |
| [10 · Integration](10-integration.md) | What does a host have to supply? |
| [11 · Milestones](11-milestones.md) | What ships first and what closes each milestone? |
| [12 · Package layout](12-package-layout.md) | Which dependencies are allowed? |
| [13 · Decision backlog](13-backlog.md) | What evidence is missing and when is it needed? |

**Start with [11](11-milestones.md) for scope, [03](03-raft-boundary.md) for the first experiment and [08](08-testing.md) for review.** Keep executable specifications in [me1/](me1/). Use [RFCs](../rfcs/README.md) to retain the reasoning behind durable decisions.
