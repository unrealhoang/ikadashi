//! M1.5: real consensus through the experimental host and the example application.
mod cluster;
#[path = "../examples/redis/kv.rs"]
mod kv;

use cluster::Cluster;
use ikadashi_runtime::{Outcome, Request, RequestId};
use kv::Set;
use std::sync::mpsc::TryRecvError;

fn set(id: u64, value: &str) -> Request<Set> {
    Request(RequestId(id), Set("color".into(), value.into()))
}

#[test]
fn connected_follower_waits_for_durability() {
    let mut g = Cluster::elected();
    g.hold(3);
    let blue = set(1, "blue");
    g.submit(1, &blue);
    assert!(g.staged(3, &blue));
    assert!(!g.acked(3), "early append acknowledgement");
    assert!(matches!(g.outcome(3, &blue), Outcome::Unknown));
    assert!(matches!(g.outcome(1, &blue), Outcome::Executed(())));
    assert_eq!(g.get(1), "blue");
    g.release(3);
    assert!(g.acked(3));
    for voter in 1..=3 {
        assert!(matches!(g.outcome(voter, &blue), Outcome::Executed(())));
        assert_eq!(g.get(voter), "blue");
    }
}

fn failover() -> Vec<String> {
    let mut g = Cluster::elected();
    let blue = set(1, "blue");
    let lost = set(2, "red");
    let green = set(3, "green");
    g.submit(1, &blue);
    assert!(matches!(g.outcome(1, &blue), Outcome::Executed(())));
    g.isolate(1);
    g.submit(1, &lost);
    assert!(g.staged(1, &lost));
    assert!(matches!(g.outcome(1, &lost), Outcome::Unknown));
    let pending = g.read(1);
    g.elect(2);
    g.submit(2, &green);
    assert_eq!(g.get(2), "green");
    assert_eq!(pending.try_recv(), Err(TryRecvError::Empty));
    g.heal();
    assert_eq!(pending.try_recv(), Err(TryRecvError::Disconnected));
    assert!(!g.staged(1, &lost));

    // A duplicate execution would change green back to blue.
    g.submit(2, &blue);
    g.check_convergence(&blue);
    for voter in 1..=3 {
        assert!(matches!(g.outcome(voter, &lost), Outcome::Unknown));
        assert!(matches!(g.outcome(voter, &blue), Outcome::Executed(())));
        assert!(matches!(g.outcome(voter, &green), Outcome::Executed(())));
        assert_eq!(g.get(voter), "green");
    }
    g.trace()
}

#[test]
fn failover_replaces_suffix_and_preserves_retry_result() {
    let trace = failover();
    assert_eq!(trace, failover());
    println!("{}", trace.join("\n"));
}
