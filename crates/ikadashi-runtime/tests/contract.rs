//! Behavioral histories. Only the adapter knows the runtime interface.
mod support;
use support::Host;

#[test]
fn no_result_or_read_before_the_committed_write_is_observed() {
    let mut host = Host::new();
    host.set(1, "old");
    host.get();
    host.drive();
    assert!(host.immediate());
    assert!(!host.deferred());
    assert!(!host.answered(1));
    host.assert_waiting();
    host.flush();
    host.drive();
    assert!(host.deferred());
    assert!(host.answered(1));
    assert_eq!(host.read().as_deref(), Some("old"));
}

#[test]
fn replay_does_not_overwrite_a_newer_value() {
    let mut host = Host::new();
    for (id, value) in [(1, "old"), (2, "new"), (1, "old")] {
        host.set(id, value);
        host.drive();
        host.flush();
        host.drive();
    }
    assert!(host.conflicts(1, "different"));
    host.get();
    host.drive();
    assert_eq!(host.read().as_deref(), Some("new"));
}

#[test]
fn an_ambiguous_flush_stops_reads_and_writes() {
    let mut host = Host::new();
    host.set(1, "old");
    host.drive();
    host.fail();
    assert!(host.stopped());
    assert!(!host.answered(1));
}

#[test]
fn receipts_are_cumulative_and_private_to_one_incarnation() {
    let mut host = Host::new();
    host.set(1, "old");
    host.set(2, "new");
    host.drive();
    let late = host.hold_first();
    host.flush();
    host.drive();
    assert!(host.answered(1));
    host.restart();
    host.set(3, "next");
    host.drive();
    late();
    host.get();
    host.drive();
    host.assert_waiting();
    host.flush();
    host.drive();
    assert_eq!(host.read().as_deref(), Some("next"));
    assert!(host.answered(1));
}

#[test]
fn local_application_alone_cannot_answer_an_authoritative_read() {
    let (mut host, resolve) = Host::with_delayed_barrier();
    host.set(1, "old");
    host.drive();
    host.flush();
    host.drive();
    assert!(host.answered(1));
    host.get();
    host.drive();
    host.assert_waiting();
    resolve();
    host.drive();
    assert_eq!(host.read().as_deref(), Some("old"));
}
