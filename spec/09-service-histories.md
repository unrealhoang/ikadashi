# 09 · Service histories

## 9.1 Verify the order independently of the application

A service supplies a deterministic transition from state and command to new state, a reply and zero or more events. Use one serial execution of the committed inputs as the oracle. Compare each replica at the same applied prefix. A replica that lags can be correct. A replica that skips an input and later converges to the same final state can still have returned a wrong answer.

## 9.2 Two histories with the same final state

Start with a register at 0. A and B are concurrent requests. A conditionally sets 0 to 1. B conditionally sets 0 to 2. Each returns whether it succeeded. C unconditionally resets the register to 0 and returns the previous value. This service emits no external events.

| Committed inputs | Reply A | Reply B | Reply C | Final value |
| --- | --- | --- | --- | --- |
| A, B, C | success | failure | 1 | 0 |
| B, A, C | failure | success | 2 | 0 |

Run both histories. Drop the winning reply, take a snapshot after C, compact, fail over and retry the winner with its original request ID. The retry must return the original success and leave the register at 0. Executing it again would succeed and corrupt the state. Reusing its ID for different content must report a conflict.

The negative control swaps the first two commands on one replica. A final-value check misses the fault. The reply history and the prefix before C must catch it. A host that requires a publisher receipt before resolving these silent commands also fails.

## 9.3 A Redis-like in-memory data structure server

Place a keyspace in one Raft group. The service implements list operations. The host sees opaque commands and results. This fixture defines its own command semantics and optional change feed. It makes no wire protocol or command compatibility claim.

Start with two lists, **ready = [a, b]** and **processing = []**. X moves the head of ready to the tail of processing atomically. Y removes the head of ready and returns it. Both clients submit concurrently.

| Committed order | Reply X | Reply Y | Final ready | Final processing |
| --- | --- | --- | --- | --- |
| X, Y | a | b | [] | [a] |
| Y, X | b | a | [] | [b] |

Both keys must share the same ordered history. A read satisfying a barrier after X sees the complete move or a later state. No reader can see the removal without the corresponding insertion. A move across independent groups would require a different coordination contract.

### Recovery with a change feed

Use the X-first history. Emit one change per modified list, source first. These are fixture events. A service with no feed can execute the same commands.

1. X emits event 1 (remove a from ready) and event 2 (append a to processing). Lose the reply and the receipt for the consumer's durable effect 1.
2. Capture the state after X, compact and fail over while event 2 still requires delivery. Retry X with its original request ID. Require reply a, ready = [b], processing = [a] and no new event IDs. Executing X twice would move b.
3. Redeliver 1 and deliver 2. Check one durable effect per ID. In a separate schedule confirm 2 first and verify that coverage cannot skip 1.
4. Apply Y. It returns b and emits event 3. Another removal on the empty list returns an empty result and consumes no ID.

Compare logical payloads by ID and count downstream effects. Duplicate or reordered delivery attempts are legal. Both examples must work without the coordinator interpreting key names, data types or commands.

### Expiry and other implicit mutations

A key's expiration can change a command result. Replicate the expiration decision or a deterministic logical time input. Test expiration before a renewal and the opposite order, then replay both under different local clocks. Apply the same rule to memory-pressure eviction when it changes logical state. A local cache may drop reconstructible data without changing that state.

## 9.4 Why the matching example matters

A matching engine motivated ME-1 because changing input order can change who receives a fill, and one request can produce many events. Those two properties are what the examples isolate. Implementing an order book is outside the release gates.
