-------------------------- MODULE Composition --------------------------
EXTENDS Integers
\* Fixed safe Raft history. Each nonempty Ready makes one committed entry
\* visible. Entry 1 emits two immutable payloads, entry 2 emits one more.
CONSTANT Fault
VARIABLE s
Last(i) == IF i = 0 THEN 0 ELSE i + 1
Min(a,b) == IF a < b THEN a ELSE b
Init ==
    s = [visible |-> 0, released |-> 0, disk |-> 0, known |-> 0,
         submitted |-> 0, actual |-> 0, seen |-> 0, replied |-> 0,
         seq |-> 0, out |-> {}, effects |-> {}, covered |-> 0,
         cut |-> 0, snap |-> 0, saved |-> {}, trimmed |-> 0,
         fence |-> FALSE, old |-> -1]

Stage ==
    /\ ~s.fence /\ s.visible = s.released /\ s.visible < 2
    /\ s' = [s EXCEPT !.visible = @ + 1]
Release ==
    /\ s.released < s.visible
    /\ s' = [s EXCEPT !.released = s.visible]
Flush ==
    /\ s.disk < s.visible
    /\ s' = [s EXCEPT !.disk = s.visible]
Observe ==
    /\ s.known < s.disk
    /\ s' = [s EXCEPT !.known = s.disk]
Submit ==
    /\ ~s.fence /\ s.submitted < s.released
    /\ s.submitted < s.known \/ Fault = "volatile"
    /\ s' = [s EXCEPT !.submitted = @ + 1]
Execute ==
    /\ s.actual < s.submitted
    /\ s' = [s EXCEPT !.actual = @ + 1]
Complete(i) ==
    /\ s.seen < i
    /\ s' = [s EXCEPT !.seen = i,
                      !.seq = @ + Last(i) - Last(s.seen),
                      !.out = @ \cup ((s.seq+1)..(s.seq+Last(i)-Last(s.seen)))]
Reply ==
    /\ s.replied < s.seen
    /\ s' = [s EXCEPT !.replied = s.seen]

\* Delivery and durable consumer dedup are refined separately in Publication.
Deliver ==
    \E id \in s.out \ s.effects : s' = [s EXCEPT !.effects = @ \cup {id}]
Confirm ==
    \E id \in s.effects \cap s.out :
        /\ id = s.covered+1 \/ Fault = "gap"
        /\ s' = [s EXCEPT !.covered = id, !.out = @ \ (1..id)]

Capture ==
    /\ s.cut = 0 /\ s.seen > s.snap
    /\ s' = [s EXCEPT !.cut = s.seen]
Persist ==
    /\ s.cut > s.snap
    \* Complete image retains even covered events. Retrying them is safe.
    /\ s' = [s EXCEPT !.snap = s.cut, !.cut = 0,
                      !.saved = IF Fault = "book" THEN {} ELSE 1..Last(s.cut)]
Compact ==
    /\ s.trimmed < s.snap
    /\ s' = [s EXCEPT !.trimmed = s.snap]

\* A peer offers cut 1. Existing submissions can finish while fenced.
Fence ==
    /\ ~s.fence /\ s.seen = 0 /\ s.known >= 1 /\ s.released = s.visible
    /\ s' = [s EXCEPT !.fence = TRUE]
Drain ==
    /\ s.fence /\ s.submitted = s.seen
    /\ s' = IF s.seen > 0 /\ Fault # "rollback"
            THEN [s EXCEPT !.fence = FALSE]
            ELSE [s EXCEPT !.fence = FALSE, !.snap = 1, !.saved = 1..2,
                           !.submitted = 1, !.actual = 1, !.seen = 1,
                           !.seq = 2, !.out = (1..2) \ (1..s.covered), !.cut = 0]

Crash ==
    /\ s.old = -1
    /\ s' = [s EXCEPT !.old = s.actual, !.visible = s.disk,
             !.released = s.disk, !.known = s.disk, !.cut = 0, !.fence = FALSE,
             !.submitted = s.snap, !.actual = s.snap, !.seen = s.snap,
             !.out = s.saved, !.covered = 0,
             !.seq = IF Fault = "reset" THEN 0 ELSE Last(s.snap)]

Next ==
    \/ Stage \/ Release \/ Flush \/ Observe \/ Submit \/ Execute
    \/ Complete(s.actual) \/ (Fault = "stale" /\ Complete(s.old))
    \/ Reply \/ Deliver \/ Confirm \/ Capture \/ Persist \/ Compact
    \/ Fence \/ Drain \/ Crash

Ordered ==
    /\ s.known <= s.disk /\ s.disk <= s.visible
    /\ s.seen <= s.actual /\ s.actual <= s.submitted
    /\ s.submitted <= Min(s.known,s.released)
Recoverable ==
    /\ s.replied <= s.disk /\ s.trimmed <= s.snap /\ s.snap <= s.seen
    /\ (1..Last(s.trimmed)) \subseteq (s.saved \cup s.effects)
Sequential ==
    /\ s.seq = Last(s.seen) /\ (1..s.covered) \subseteq s.effects
    /\ s.out = (1..s.seq) \ (1..s.covered)
    /\ s.effects \subseteq 1..Last(s.disk)
NoRollback == [][s.fence /\ ~s'.fence /\ s'.old = s.old => s'.seen >= s.seen]_s
Spec == Init /\ [][Next]_s
========================================================================
