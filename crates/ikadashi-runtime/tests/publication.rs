//! A second application exercises the optional publisher without changing the host.
#[path = "../examples/redis/mocks.rs"]
mod mocks;
use ikadashi_runtime::*;
use mocks::*;

struct Echo;
impl Application for Echo {
    type Command = u64;
    type Query = ();
    type Value = ();
    type Reply = u64;
    type Event = u64;
    fn apply(&mut self, n: &u64) -> Transition<u64, u64> {
        Transition {
            reply: *n,
            events: vec![*n, *n + 1],
        }
    }
    fn query(&self, (): ()) {}
}
#[derive(Default)]
struct Sink(Vec<(EventId, u64)>);
impl Publisher<u64> for Sink {
    fn offer(&mut self, id: EventId, value: &u64) -> bool {
        self.0.push((id, *value));
        self.0.len() > 1
    }
}
#[test]
fn a_lost_receipt_repeats_the_same_event_without_delaying_the_reply() {
    let mut host = Runtime::new(Echo, Leader::at(0), Disk::memory(), Network::default());
    let request = Request(RequestId(7), 42);
    host.propose(request.clone()).unwrap();
    while host.drive().unwrap() {}
    assert_eq!(host.outcome(&request), Outcome::Executed(&42));
    let mut sink = Sink::default();
    assert!(!host.publish(&mut sink).unwrap());
    while host.publish(&mut sink).unwrap() {}
    assert_eq!(
        sink.0,
        [(EventId(1), 42), (EventId(1), 42), (EventId(2), 43)]
    );
}
