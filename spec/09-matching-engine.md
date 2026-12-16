# 09 · Reference market

## 9.1 A single history for integration

Use one market with integer ticks and quantities, deterministic price then time priority and stable client request identities. For this fixture only, emit one trade event per fill. Resting a sell order produces a client result and no trade event. These choices make the expected trace easy to compute independently.

| Step | Input | Expected book or external observation |
| --- | --- | --- |
| 1 | A sells 2 at 100 | A rests first. |
| 2 | B sells 3 at 100 | B rests behind A. |
| 3 | X buys 4 at 100 | Trade 1 fills A for 2. Trade 2 fills B for 2. B has 1 left. |
| 4 | Consumer commits 1. Drop its receipt and X's reply. | The consumer has one durable effect. X has an unknown outcome at the gateway. |
| 5 | Persist a cut, compact, lose the leader, recover elsewhere. | B still has 1. Original results and both unconfirmed payloads are recoverable. |
| 6 | Retry X unchanged, then reuse X with quantity 5. | Return the original result for the retry. Reject conflicting reuse. Neither creates a trade. |
| 7 | Redeliver 1 and deliver 2. | Exactly one durable effect per ID. |
| 8 | Y buys 1 at 100 | Trade 3 consumes B's remaining unit. The book is empty. |

## 9.2 Variants that distinguish designs

- Confirm 2 before 1 at an independent idempotent sink. Coverage must stop before the gap. An order-sensitive sink can buffer 2 until 1 arrives.
- Interrupt a leader before X commits, replace that suffix with another request and query X. Never attribute the other result to X.
- Read B immediately after a successful X reply from a different replica. A successful authoritative read must reflect X or a later committed transition. A partitioned replica may have to wait or return unavailable.
- Repeat with a consumer outage across snapshot creation and restart. Rebuild exact payloads even if the resulting book and sequence counter alone would look correct.

P0 supplies outputs as inputs. This proposed consumer computes fills, so it can catch a divergent price-time ordering that a predetermined output vector cannot expose. Pricing rules and participant financial logic remain outside the coordination crate.
