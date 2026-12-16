use ikadashi_machine::{Command, Coordinator, Image, Outcome, WriteId};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) fn fill() -> Command {
    Command {
        request: 1,
        outputs: vec![11, 22],
    }
}
pub(super) fn silent() -> Command {
    Command {
        request: 2,
        outputs: vec![],
    }
}
pub(super) fn next() -> Command {
    Command {
        request: 3,
        outputs: vec![33],
    }
}

// The physical journal and volatile engine are outside the decision layer.
// Each accepted write in this fixture also advances the Raft commit by one.
pub(super) struct Sim {
    node: Coordinator,
    epoch: u64,
    log: Vec<Command>,
    durable: u64,
    origin: u64,
    base: u64,
    image: Arc<Image>,
    actual: u64,
    effects: BTreeMap<u64, u64>,
}

impl Sim {
    pub(super) fn new() -> Self {
        Self {
            node: Coordinator::recover(1, Arc::default(), 0, 2),
            epoch: 1,
            log: vec![],
            durable: 0,
            origin: 0,
            base: 0,
            image: Arc::default(),
            actual: 0,
            effects: BTreeMap::new(),
        }
    }
    pub(super) fn acquire(&mut self, capacity: bool) -> bool {
        self.node.acquire(Some(2), capacity)
    }
    pub(super) fn immediate(&self) -> Option<u64> {
        self.node.immediate().map(|r| r.0)
    }
    pub(super) fn may_step(&self) -> bool {
        self.node.can_step()
    }
    pub(super) fn stage(&mut self, accept: bool, c: Command) -> bool {
        if !accept {
            return false;
        }
        let write = WriteId(self.base + self.log.len() as u64 - self.origin + 1);
        self.log.push(c);
        self.node.visible(self.epoch, write)
    }
    pub(super) fn release(&mut self) -> bool {
        self.node.release(self.base + self.log.len() as u64)
    }
    pub(super) fn write(&mut self, c: Command) {
        assert!(self.node.acquire(Some(c.outputs.len()), true));
        assert!(self.stage(true, c));
        assert!(self.release());
    }
    pub(super) fn empty(&mut self) {
        assert!(self.node.acquire(None, true));
        assert!(self.release());
    }
    pub(super) fn flush(&mut self) {
        self.durable = self.base + self.log.len() as u64;
    }
    pub(super) fn notify(&mut self) {
        self.node
            .persist(self.epoch, WriteId(self.durable - self.origin));
    }
    pub(super) fn persisted(&self) -> u64 {
        self.node.deferred_through()
    }
    pub(super) fn submit(&mut self, i: u64) -> bool {
        self.node.submit(i)
    }
    pub(super) fn execute(&mut self) {
        self.actual += 1;
    }
    pub(super) fn complete(&mut self) {
        let start = (self.applied() - self.base) as usize;
        let end = (self.actual - self.base) as usize;
        self.node
            .completed(self.epoch, self.actual, &self.log[start..end]);
    }
    pub(super) fn applied(&self) -> u64 {
        self.node.applied()
    }
    pub(super) fn answer(&self, c: Command) -> Option<Vec<u64>> {
        match self.node.lookup(&c) {
            Outcome::Executed(ids) => Some(ids),
            _ => None,
        }
    }
    pub(super) fn conflict(&self) -> bool {
        self.node.lookup(&Command {
            request: 1,
            outputs: vec![999],
        }) == Outcome::Conflict
    }
    pub(super) fn capture(&self) -> Arc<Image> {
        self.node.capture()
    }
    pub(super) fn persist(&mut self, image: Arc<Image>) {
        assert!(self.node.snapshot_durable(self.epoch, &image));
        self.image = image;
    }
    pub(super) fn compact(&mut self) -> bool {
        let n = self.node.compact_through();
        if n <= self.base {
            return false;
        }
        self.log.drain(..(n - self.base) as usize);
        self.base = n;
        true
    }
    pub(super) fn log_len(&self) -> usize {
        self.log.len()
    }
    pub(super) fn fence(&mut self, image: Arc<Image>) {
        assert!(self.node.fence(image));
    }
    pub(super) fn can_install(&self) -> bool {
        self.node.installable()
    }
    pub(super) fn install(&mut self) -> bool {
        let Some(image) = self.node.finish_drain() else {
            return false;
        };
        self.image = image;
        self.log.clear();
        self.durable = self.image.index();
        self.base = self.durable;
        self.restart();
        true
    }
    pub(super) fn restart(&mut self) {
        self.epoch += 1;
        self.log.truncate((self.durable - self.base) as usize);
        self.origin = self.durable;
        self.actual = self.image.index();
        self.node = Coordinator::recover(self.epoch, self.image.clone(), self.durable, 2);
    }
    pub(super) fn old_notifications(&mut self) {
        self.node.persist(self.epoch - 1, WriteId(1));
        self.node.completed(self.epoch - 1, 1, &[fill()]);
    }
    pub(super) fn drain(&mut self) {
        while self.submit(self.actual + 1) {
            self.execute();
        }
        self.complete();
    }
    pub(super) fn commit_and_apply(&mut self, c: Command) {
        self.write(c);
        self.flush();
        self.notify();
        self.drain();
    }
    pub(super) fn send(&self, id: u64) -> Option<u64> {
        self.node.retry(id)
    }
    pub(super) fn deliver(&mut self, id: u64) {
        let payload = self.send(id).expect("redelivery available");
        // Atomic insert-if-absent is the consumer's transaction.
        assert_eq!(*self.effects.entry(id).or_insert(payload), payload);
    }
    pub(super) fn confirm(&mut self, id: u64) {
        assert!(self.effects.contains_key(&id));
        self.node.confirm(id);
    }
    pub(super) fn effects(&self) -> Vec<(u64, u64)> {
        self.effects.iter().map(|(&k, &v)| (k, v)).collect()
    }
}

// Two transactions at Raft index 1. Only the replacement is committed.
// Keep the transaction number independent of the unchanged log index.
pub(super) fn replace_suffix(a: Command, b: Command) -> (Option<Vec<u64>>, Option<Vec<u64>>) {
    let mut s = Sim::new();
    assert!(s.node.acquire(Some(0), true));
    assert!(s.stage(true, a.clone()));
    assert!(s.node.release(0));
    s.node.persist(1, WriteId(1));
    assert!(!s.submit(1));
    assert!(s.node.acquire(Some(b.outputs.len()), true));
    s.log[0] = b.clone();
    assert!(s.node.visible(1, WriteId(2)));
    assert!(s.node.release(1));
    s.node.persist(1, WriteId(1));
    assert!(!s.submit(1));
    s.node.persist(1, WriteId(2));
    s.drain();
    (s.answer(a), s.answer(b))
}
