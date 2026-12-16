------------------------- MODULE Publication -------------------------
EXTENDS Naturals

\* ME-1 P1-P3. Two committed commands emit [1,2] and [] respectively.
\* Event IDs stand for immutable payloads. One durable consumer.
CONSTANTS Unsafe, RepeatEffect
Events == 1..2
VARIABLES applied, snapshot, logPresent, cache, flight, effects, ack, epoch
vars == <<applied, snapshot, logPresent, cache, flight, effects, ack, epoch>>

Init ==
    /\ applied = 0 /\ snapshot = 0 /\ logPresent = TRUE
    /\ cache = {} /\ flight = {} /\ ack = {} /\ epoch = 1
    /\ effects = [i \in Events |-> 0]

Apply ==
    /\ applied < 2
    /\ applied' = applied + 1
    /\ cache' = IF applied = 0 THEN Events ELSE cache
    /\ UNCHANGED <<snapshot, logPresent, flight, effects, ack, epoch>>

Capture ==
    /\ applied = 2 /\ snapshot = 0
    /\ snapshot' = applied
    /\ UNCHANGED <<applied, logPresent, cache, flight, effects, ack, epoch>>

Send(i) ==
    /\ i \in cache /\ i \notin flight /\ i \notin ack
    /\ flight' = flight \cup {i}
    /\ UNCHANGED <<applied, snapshot, logPresent, cache, effects, ack, epoch>>

Consume(i) ==
    /\ i \in flight
    /\ flight' = flight \ {i}
    \* Durable deduplication and the effect are one downstream transaction.
    /\ effects' = [effects EXCEPT ![i] = IF @ = 0 \/ RepeatEffect THEN @ + 1 ELSE @]
    /\ UNCHANGED <<applied, snapshot, logPresent, cache, ack, epoch>>

Confirm(i) ==
    /\ effects[i] > 0 /\ i \notin ack
    /\ ack' = ack \cup {i}
    /\ UNCHANGED <<applied, snapshot, logPresent, cache, flight, effects, epoch>>

Compact ==
    /\ logPresent /\ snapshot = 2
    /\ Unsafe \/ ack = Events
    /\ logPresent' = FALSE
    /\ UNCHANGED <<applied, snapshot, cache, flight, effects, ack, epoch>>

Failover ==
    /\ epoch = 1
    /\ epoch' = 2
    \* Recover the applied prefix by replay. Snapshot alone lacks trade payloads.
    /\ cache' = IF logPresent /\ applied > 0 THEN Events ELSE {}
    /\ flight' = {} /\ ack' = {}
    /\ UNCHANGED <<applied, snapshot, logPresent, effects>>

Next ==
    \/ Apply \/ Capture \/ Compact \/ Failover
    \/ \E i \in Events : Send(i) \/ Consume(i) \/ Confirm(i)

TypeOK ==
    /\ applied \in 0..2 /\ snapshot \in {0,2} /\ snapshot <= applied
    /\ logPresent \in BOOLEAN /\ epoch \in 1..2
    /\ cache \subseteq Events /\ flight \subseteq cache /\ ack \subseteq Events
    /\ effects \in [Events -> Nat]

Recoverable == \A i \in Events : effects[i] > 0 \/ logPresent
AtMostOnce == \A i \in Events : effects[i] <= 1
SoundAck == \A i \in ack : effects[i] = 1
EventuallyDelivered == <>(\A i \in Events : effects[i] = 1)

Spec ==
    /\ Init /\ [][Next]_vars
    /\ WF_vars(Apply)
    /\ \A i \in Events : WF_vars(Send(i)) /\ WF_vars(Consume(i))
=====================================================================
