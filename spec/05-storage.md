# 05 · Storage contract and qualification

## 5.1 The unit of evidence

Let W be the ordered logical transactions for one group. A transaction can truncate a suffix, append replacements and change associated persistent metadata. A successful stage exposes the entire transition to the caller. A failed admission exposes none. The visible state is the ordered fold through V. The durable state is the fold through D. The coordinator has evidence only through K, with K ≤ D ≤ V.

An acknowledgement for transaction 8 covers transactions 1 through 8 even if transaction 7 replaced entries from transaction 3. An old entry's bytes need not remain accessible. No rule equates transaction 8 with Raft index 8.

## 5.2 One proposed qualification suite

Run the same histories against a deterministic participant and the first persistent backend. Compare recovered logical records with an independent fold. Generate the allowed recovered prefixes from the observed success and failure boundaries before running the case.

| History | Required observation |
| --- | --- |
| Stage an append while withholding the flush | Entries, term and range queries agree before release. No durable success is inferred. |
| Replace an uncommitted suffix at the same index and advance term | Every read sees a compatible state. Restart exposes a valid transaction prefix. |
| Persist a vote and then append, with one cumulative receipt | Recovery includes both after that receipt. No acknowledged vote is lost. |
| Crash after a flush before its notification | Recovery can reveal more work than K. The host rebuilds evidence from recovered state. |
| Report an ambiguous write failure | Stop normal acknowledgements. Validate recovery before reopening. |
| Resume an old writer after transferring ownership | The obsolete writer cannot change data reachable by the new owner. |

**Durability claim.** Specify the failure model for the chosen backend. Process termination exercises interrupted writes and recovery logic. Power loss, filesystem ordering and controller caches require separate evidence. Report the strongest failure actually exercised.

## 5.3 Selection experiment

Compare candidate backends on the same append, truncate and vote history. Measure foreground staging time while flushes stall, restart work, retained memory and the ability to exclude an obsolete writer. Reject any candidate that cannot demonstrate S1–S4 and F1 before comparing throughput. [D4](13-open-questions.md) records the decision. There is no preferred on-disk format yet.
