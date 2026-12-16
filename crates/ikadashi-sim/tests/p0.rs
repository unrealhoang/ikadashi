//! ME-1 adversarial histories. The adapter owns storage and the downstream transaction.
mod support;
use support::*;

#[test]
fn release_requires_visibility_and_deferred_work_waits_for_evidence() {
    let mut s = Sim::new();
    assert!(!s.acquire(false));
    assert!(s.acquire(true));
    assert!(!s.may_step());
    assert_eq!(s.immediate(), Some(1));
    assert_eq!(s.persisted(), 0);
    assert!(!s.acquire(true));
    assert!(!s.release());
    assert!(!s.stage(false, fill()));
    assert!(!s.release());
    assert!(s.stage(true, fill()));
    s.flush();
    s.notify();
    assert!(s.release()); // receipt raced release
    assert_eq!(s.persisted(), 1);
    s.write(silent());
    s.empty();
    assert_eq!(s.persisted(), 1);
    s.flush();
    assert_eq!(s.persisted(), 1);
    s.notify();
    assert_eq!(s.persisted(), 3);
    assert!(s.may_step());
}

#[test]
fn only_contiguous_observed_execution_can_answer() {
    let mut s = Sim::new();
    s.write(fill());
    s.write(silent());
    s.flush();
    assert!(!s.submit(1));
    s.notify();
    assert!(!s.submit(2));
    assert!(s.submit(1));
    assert!(s.submit(2));
    s.execute();
    assert_eq!(s.applied(), 0);
    assert_eq!(s.answer(fill()), None);
    assert_eq!(s.send(1), None);
    s.execute();
    s.complete();
    assert_eq!(s.applied(), 2);
    assert_eq!(s.answer(fill()), Some(vec![1, 2]));
    assert_eq!(s.answer(silent()), Some(vec![]));
    assert!(s.conflict());
    assert_eq!(s.send(3), None);
}

#[test]
fn stale_receipts_cannot_certify_a_replacement_or_another_execution() {
    let mut s = Sim::new();
    s.write(fill());
    s.restart();
    s.write(silent());
    s.old_notifications();
    assert_eq!(s.persisted(), 0);
    s.flush();
    s.restart(); // durable but notification lost
    assert!(s.submit(1));
    s.execute();
    s.old_notifications();
    assert_eq!(s.applied(), 0);
    s.complete();
    assert_eq!(s.answer(fill()), None);
    assert_eq!(s.answer(silent()), Some(vec![]));
}

#[test]
fn capture_is_immutable_and_install_rechecks_after_drain() {
    let mut s = Sim::new();
    s.commit_and_apply(fill());
    let cut = s.capture();
    s.write(silent());
    s.flush();
    s.notify();
    assert!(s.submit(2));
    s.fence(cut.clone());
    assert!(!s.submit(3));
    assert!(!s.can_install());
    s.execute();
    s.complete();
    assert!(!s.install());
    assert_eq!(s.applied(), 2);
    assert!(!s.compact());
    s.persist(cut);
    assert!(s.compact());
    assert_eq!(s.log_len(), 1);
    s.restart();
    assert_eq!(s.applied(), 1);
    s.drain();
    assert_eq!(s.answer(silent()), Some(vec![]));
}

#[test]
fn remote_install_survives_crash_on_either_side_of_atomic_switch() {
    let mut leader = Sim::new();
    leader.commit_and_apply(fill());
    for switch in [false, true] {
        let mut follower = Sim::new();
        follower.fence(leader.capture());
        assert!(follower.can_install());
        assert!(!follower.acquire(true));
        if switch {
            assert!(follower.install());
        }
        follower.restart();
        assert_eq!(follower.applied(), u64::from(switch));
        assert_eq!(follower.send(2), switch.then_some(22));
    }
}

#[test]
fn gap_and_outage_hold_capacity_until_contiguous_durable_coverage() {
    let mut s = Sim::new();
    s.commit_and_apply(fill());
    assert!(!s.acquire(true));
    s.deliver(2);
    s.confirm(2);
    assert_eq!(s.send(1), Some(11));
    assert!(!s.acquire(true));
    s.deliver(1);
    s.confirm(1);
    assert_eq!(s.send(2), None);
    assert!(s.acquire(true));
}

#[test]
fn failover_at_each_cut_preserves_results_ids_and_downstream_effects() {
    for crash in 0..=10 {
        let mut s = Sim::new();
        s.write(fill());
        s.flush();
        for step in 0..=10 {
            if step == crash {
                s.restart();
                s.drain();
            }
            match step {
                0 => s.notify(),
                1 => {
                    s.submit(1);
                }
                2 if s.applied() == 0 => s.execute(),
                3 => s.complete(),
                4 => s.deliver(1),
                5 => s.persist(s.capture()),
                6 => assert!(s.compact()),
                7 => s.deliver(1), // lost receipt
                8 => s.confirm(1),
                9 => s.deliver(2),
                _ => {}
            }
        }
        s.deliver(2);
        s.confirm(2);
        s.confirm(1);
        assert_eq!(s.effects(), [(1, 11), (2, 22)]);
        assert_eq!(s.answer(fill()), Some(vec![1, 2]));
        s.commit_and_apply(fill());
        s.commit_and_apply(silent());
        s.commit_and_apply(next());
        assert_eq!(s.answer(next()), Some(vec![3]));
        assert_eq!(s.send(3), Some(33));
    }
}

#[test]
fn replacing_a_durable_uncommitted_suffix_does_not_complete_its_request() {
    let (old, replacement) = replace_suffix(fill(), silent());
    assert_eq!(old, None);
    assert_eq!(replacement, Some(vec![]));
}

#[test]
fn drain_blocks_otherwise_eligible_work_and_reopens_on_rejection() {
    let mut leader = Sim::new();
    leader.commit_and_apply(fill());
    let mut s = Sim::new();
    s.write(fill());
    s.write(silent());
    s.flush();
    s.notify();
    assert!(s.submit(1));
    s.fence(leader.capture());
    assert!(!s.submit(2));
    s.execute();
    s.complete();
    assert!(!s.install());
    assert!(s.submit(2));
}

#[test]
fn replay_loses_volatile_receipts_but_retains_durable_effects() {
    let mut s = Sim::new();
    s.commit_and_apply(fill());
    s.deliver(1);
    s.confirm(1);
    s.restart();
    assert!(!s.may_step());
    s.drain();
    s.deliver(1);
    s.deliver(2);
    assert_eq!(s.effects(), [(1, 11), (2, 22)]);
}
