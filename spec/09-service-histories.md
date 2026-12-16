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

## 9.3 Exercise output recovery on the same host

Use a second deterministic transition that updates two keys and emits one event per changed key in canonical key order. Begin with an empty map.

1. Request X sets a to 1 and b to 2. Expect events 1 and 2. Drop X's reply and the receipt for the consumer's durable effect 1.
2. Take a cut while 2 still needs delivery. Compact and fail over. Retry X. Expect the original reply, stable payloads and no new event IDs.
3. Redeliver 1 and deliver 2. Each downstream effect must occur exactly once. In a separate schedule confirm 2 first and verify that coverage cannot skip 1.
4. Set b to 2 again under a fresh ID. This unchanged value emits nothing. Change b to 3 and expect event 3.

Compare logical payloads by ID and count downstream effects. Duplicate or reordered delivery attempts are legal. The host must pass both examples without inspecting key names or interpreting command payloads.

## 9.4 Why the matching example matters

A matching engine motivated ME-1 because changing input order can change who receives a fill, and one request can produce many events. Those two properties are what the examples isolate. Implementing an order book is outside the release gates.
