------------------------- MODULE ReadyPrefix -------------------------
EXTENDS Naturals
\* R1-R3, S1-S4. Ready 2 has no write but inherits Ready 1's dependency.
CONSTANT SkipEmpty
Writes == <<1, 0, 1>>
Need == <<1, 1, 2>>
VARIABLES released, visible, durable, known, notified, sent
vars == <<released, visible, durable, known, notified, sent>>
Init == released = 0 /\ visible = 0 /\ durable = 0 /\ known = 0 /\ notified = 0 /\ sent = 0

\* Collapse acquire, synchronous staging and release into one transition.
Release ==
    /\ released < 3
    /\ visible' = visible + Writes[released + 1]
    /\ released' = released + 1
    /\ UNCHANGED <<durable, known, notified, sent>>

Flush ==
    /\ durable < visible
    /\ durable' \in (durable + 1)..visible
    /\ UNCHANGED <<released, visible, known, notified, sent>>

Observe ==
    /\ known < durable
    /\ known' \in (known + 1)..durable
    /\ UNCHANGED <<released, visible, durable, notified, sent>>

Eligible(r) == Need[r] <= known \/ (SkipEmpty /\ Writes[r] = 0)
Notify ==
    /\ \E r \in (notified + 1)..released : Eligible(r) /\ notified' = r
    /\ UNCHANGED <<released, visible, durable, known, sent>>

SendDeferred ==
    /\ sent < released /\ Eligible(sent + 1)
    /\ sent' = sent + 1
    /\ UNCHANGED <<released, visible, durable, known, notified>>

Next == Release \/ Flush \/ Observe \/ Notify \/ SendDeferred
PrefixSafe ==
    /\ known <= durable /\ durable <= visible
    /\ \A r \in 1..released : Need[r] <= visible
    /\ \A r \in 1..notified : Need[r] <= known
    /\ \A r \in 1..sent : Need[r] <= known
Drained == <>(notified = 3 /\ sent = 3)
Spec ==
    /\ Init /\ [][Next]_vars
    /\ WF_vars(Release) /\ WF_vars(Flush) /\ WF_vars(Observe)
    /\ WF_vars(Notify) /\ WF_vars(SendDeferred)
=====================================================================
