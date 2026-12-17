//! Simulated executor. Deadlines are absolute and can change on peer input.
use ikadashi_runtime::*;
use std::time::Duration;

fn at(ms: i64) -> Instant {
    Instant::from_nanos(ms * 1_000_000)
}

#[test]
fn wake_only_for_the_current_deadline() {
    let mut host = Runtime::new(Idle, Timer(None), Idle, Idle);
    assert_eq!(host.poll_timeout(), None);
    host.handle_timeout(at(0)).unwrap();
    assert_eq!(host.poll_timeout(), None);

    host.receive(Some(at(10))).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(10)));
    assert_eq!(host.poll_timeout(), Some(at(10)));
    host.receive(Some(at(20))).unwrap();
    host.handle_timeout(at(10)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(20)));
    host.handle_timeout(at(20)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(30)));
    host.handle_timeout(at(20)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(30)));

    // This adapter coalesces missed intervals relative to actual delivery.
    host.handle_timeout(at(57)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(67)));
    host.receive(None).unwrap();
    host.handle_timeout(at(67)).unwrap();
    assert_eq!(host.poll_timeout(), None);
}

#[test]
fn backward_sample_cannot_rewind_consensus() {
    let mut host = Runtime::new(Idle, Timer(None), Idle, Idle);
    host.handle_timeout(at(50)).unwrap();
    // A transition can arm an already overdue deadline.
    host.receive(Some(at(10))).unwrap();
    host.handle_timeout(at(25)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(10)));
    host.handle_timeout(at(50)).unwrap();
    assert_eq!(host.poll_timeout(), Some(at(60)));
}

struct Timer(Option<Instant>);
impl Consensus<()> for Timer {
    type Write = ();
    type Message = Option<Instant>;
    fn poll_timeout(&self) -> Option<Instant> {
        self.0
    }
    fn handle_timeout(&mut self, now: Instant) {
        self.0 = now.checked_add(Duration::from_millis(10));
    }
    fn receive(&mut self, deadline: Self::Message) {
        self.0 = deadline;
    }
    fn ready(&mut self) -> Option<Ready<'_, (), (), Self::Message>> {
        None
    }
    fn propose(&mut self, _: Request<()>) {
        unreachable!()
    }
    fn read_index(&mut self, _: Barrier) {
        unreachable!()
    }
    fn persisted(&mut self, _: Persisted) {
        unreachable!()
    }
    fn applied(&mut self, _: Applied) {
        unreachable!()
    }
}

struct Idle;
impl Transport<Option<Instant>> for Idle {
    fn send(&mut self, _: Option<Instant>) {
        unreachable!()
    }
}
impl Storage<()> for Idle {
    type Permit = ();
    fn reserve(&mut self) -> Option<()> {
        Some(())
    }
    fn stage(&mut self, _: (), _: (), _: Flush) -> Result<(), Fault> {
        unreachable!()
    }
}
impl Application for Idle {
    type Command = ();
    type Query = ();
    type Reply = ();
    type Value = ();
    type Event = ();
    fn apply(&mut self, _: &()) -> Transition<(), ()> {
        unreachable!()
    }
    fn query(&self, _: ()) {
        unreachable!()
    }
}
