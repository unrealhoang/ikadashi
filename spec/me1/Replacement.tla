-------------------------- MODULE Replacement --------------------------
EXTENDS Naturals
\* One Raft index. Transaction 1 contains uncommitted A. Transaction 2
\* truncates A, appends B and commits B atomically. Transaction 3 retries B.
CONSTANT ByIndex
Fold == <<[entry |-> "A", commit |-> 0],
          [entry |-> "B", commit |-> 1],
          [entry |-> "B", commit |-> 2]>>
VARIABLE r
Init == r = [v |-> 0, d |-> 0, k |-> 0, applied |-> 0, result |-> {},
             executions |-> 0, replies |-> {}, restarted |-> FALSE]
Stage ==
    /\ r.v < 3 /\ r' = [r EXCEPT !.v = @ + 1]
Flush ==
    \E n \in (r.d + 1)..r.v : r' = [r EXCEPT !.d = n]
Learn ==
    \E n \in (r.k + 1)..r.d : r' = [r EXCEPT !.k = n]
Apply ==
    /\ r.k > 0 /\ r.applied < Fold[r.k].commit
    /\ LET request == Fold[r.k].entry
       IN r' = [r EXCEPT !.applied = @ + 1, !.result = @ \cup {request},
                         !.executions = IF request \in r.result THEN @ ELSE @ + 1]
Respond ==
    /\ r.applied > 0
    /\ r' = [r EXCEPT !.replies = @ \cup (IF ByIndex THEN {"A"} ELSE r.result)]
Restart ==
    /\ ~r.restarted
    /\ r' = [r EXCEPT !.v = r.d, !.k = r.d, !.restarted = TRUE,
                      !.applied = 0, !.executions = 0, !.result = {}]
Truthful ==
    /\ r.k <= r.d /\ r.d <= r.v
    /\ r.replies \subseteq (IF r.d >= 2 THEN {"B"} ELSE {})
    /\ r.executions <= 1
    /\ r.result = (IF r.applied > 0 THEN {"B"} ELSE {})
Next == Stage \/ Flush \/ Learn \/ Apply \/ Respond \/ Restart
Spec == Init /\ [][Next]_r
=========================================================================
