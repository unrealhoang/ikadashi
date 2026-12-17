#[path = "../../examples/redis/kv.rs"]
mod kv;
#[path = "../../examples/redis/mocks.rs"]
mod mocks;
use ikadashi_runtime::*;
use kv::{Kv, Set};
use mocks::*;
use std::{cell::RefCell, collections::VecDeque, rc::Rc, sync::mpsc::Receiver};

pub(crate) struct Host {
    pub(crate) runtime: Runtime<Kv, Leader<Set>, Disk<Set>, Network>,
    network: Network,
    writes: Rc<RefCell<VecDeque<Flush>>>,
    query: Option<Receiver<Option<String>>>,
}
fn request(id: u64, v: &str) -> Request<Set> {
    Request(RequestId(id), Set("k".into(), v.into()))
}
impl Host {
    pub(crate) fn new() -> Self {
        Self::using(Leader::at(0))
    }
    pub(crate) fn assert_waiting(&self) {
        assert_eq!(
            self.query.as_ref().unwrap().try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        );
    }
    pub(crate) fn with_delayed_barrier() -> (Self, impl FnOnce()) {
        let slot = PendingBarrier::default();
        let mut leader = Leader::at(0);
        leader.delay = Some(slot.clone());
        (Self::using(leader), move || {
            let (context, index) = slot.borrow_mut().take().unwrap();
            context.resolve(index);
        })
    }
    fn using(leader: Leader<Set>) -> Self {
        let network = Network::default();
        let writes = Rc::default();
        let mut disk = Disk::memory();
        disk.held = Some(Rc::clone(&writes));
        let runtime = Runtime::new(Kv::default(), leader, disk, network.clone());
        Self {
            network,
            writes,
            runtime,
            query: None,
        }
    }
    pub(crate) fn set(&mut self, id: u64, v: &str) {
        self.runtime.propose(request(id, v)).unwrap();
    }
    pub(crate) fn get(&mut self) {
        self.query = Some(self.runtime.read("k".to_owned()).unwrap());
    }
    pub(crate) fn read(&self) -> Option<String> {
        self.query.as_ref().unwrap().try_recv().ok().flatten()
    }
    pub(crate) fn drive(&mut self) {
        while self.runtime.drive().unwrap() {}
    }
    pub(crate) fn immediate(&self) -> bool {
        self.network.0.borrow().contains(&Message::Immediate)
    }
    pub(crate) fn deferred(&self) -> bool {
        self.network.0.borrow().contains(&Message::Deferred)
    }
    pub(crate) fn flush(&self) {
        self.writes.borrow_mut().pop_front().unwrap().durable();
    }
    pub(crate) fn answered(&self, id: u64) -> bool {
        matches!(
            self.runtime.outcome(&request(id, "old")),
            Outcome::Executed(())
        )
    }
    pub(crate) fn conflicts(&self, id: u64, v: &str) -> bool {
        matches!(self.runtime.outcome(&request(id, v)), Outcome::Conflict)
    }
}

#[derive(Default)]
struct Memory(Option<Image<Kv>>);
impl Snapshots<Kv> for Memory {
    fn capture(&mut self, image: Image<Kv>) {
        self.0 = Some(image);
    }
    fn restore(&mut self) -> Result<Image<Kv>, Fault> {
        self.0.take().ok_or(Fault)
    }
}
impl Host {
    pub(crate) fn hold_first(&self) -> impl FnOnce() + use<> {
        let receipt = self.writes.borrow_mut().pop_front().unwrap();
        move || receipt.durable()
    }
    pub(crate) fn fail(&self) {
        self.writes.borrow_mut().pop_front().unwrap().failed();
    }
    pub(crate) fn stopped(&mut self) -> bool {
        self.runtime.drive().is_err()
            && self.runtime.read("k".to_string()).is_err()
            && self.runtime.propose(request(2, "later")).is_err()
    }
    pub(crate) fn restart(&mut self) {
        let mut memory = Memory::default();
        self.runtime.capture(&mut memory).unwrap();
        let image = memory.restore().unwrap();
        let leader = Leader::at(image.index().0);
        let mut disk = Disk::memory();
        disk.held = Some(self.writes.clone());
        self.runtime = Runtime::from_cut(image, leader, disk, self.network.clone());
    }
}
