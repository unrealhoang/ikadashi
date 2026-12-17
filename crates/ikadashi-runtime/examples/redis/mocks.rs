use ikadashi_runtime::*;
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

#[derive(Debug, PartialEq)]
pub(crate) enum Message {
    Immediate,
    Deferred,
}

#[derive(Clone, Default)]
pub(crate) struct Network(pub(crate) Rc<RefCell<Vec<Message>>>);
impl Transport<Message> for Network {
    fn send(&mut self, message: Message) {
        self.0.borrow_mut().push(message);
    }
}

#[derive(Default)]
pub(crate) struct Disk<C> {
    log: Vec<Request<C>>,
    pub(crate) held: Option<Rc<RefCell<VecDeque<Flush>>>>,
}
impl<C> Storage<Request<C>> for Disk<C> {
    type Permit = ();
    fn reserve(&mut self) -> Option<()> {
        Some(())
    }
    fn stage(&mut self, (): (), write: Request<C>, receipt: Flush) -> Result<(), Fault> {
        self.log.push(write);
        if let Some(held) = &self.held {
            held.borrow_mut().push_back(receipt);
        } else {
            receipt.durable();
        }
        Ok(())
    }
}
impl<C> Disk<C> {
    pub(crate) fn memory() -> Self {
        Self {
            log: Vec::new(),
            held: None,
        }
    }
}

// One simulated leader. Read barriers include all proposals accepted so far.
// This deliberately puts commitment and the write in one synthetic Ready.
pub(crate) type PendingBarrier = Rc<RefCell<Option<(Barrier, Index)>>>;
pub(crate) struct Leader<C> {
    pub(crate) delay: Option<PendingBarrier>,
    pub(crate) queue: VecDeque<Request<C>>,
    pub(crate) applied: u64,
    pub(crate) released: u64,
    pub(crate) base: u64,
}
impl<C> Leader<C> {
    pub(crate) fn at(base: u64) -> Self {
        Self {
            delay: None,
            queue: VecDeque::new(),
            applied: base,
            released: 0,
            base,
        }
    }
}
impl<C: Clone> Consensus<C> for Leader<C> {
    type Write = Request<C>;
    type Message = Message;
    fn propose(&mut self, r: Request<C>) {
        self.queue.push_back(r);
    }
    // This fixed leader has no elections or heartbeat timer.
    fn poll_timeout(&self) -> Option<Instant> {
        None
    }
    fn handle_timeout(&mut self, _: Instant) {}
    fn receive(&mut self, _: Message) {}
    fn read_index(&mut self, b: Barrier) {
        let index = Index(self.base + self.released + self.queue.len() as u64);
        if let Some(delay) = &self.delay {
            *delay.borrow_mut() = Some((b, index));
        } else {
            b.resolve(index);
        }
    }
    fn ready(&mut self) -> Option<Ready<'_, C, Request<C>, Message>> {
        let r = self.queue.pop_front()?;
        let next = self.released + 1;
        Some(Ready {
            id: ReadyId(next),
            write: Some(r.clone()),
            immediate: vec![Message::Immediate],
            deferred: vec![Message::Deferred],
            committed: vec![(Index(self.base + next), Some(r))],
            advance: Box::new(move |_| self.released = next),
        })
    }
    fn persisted(&mut self, p: Persisted) {
        assert!(p.through().0 <= self.released);
    }
    fn applied(&mut self, a: Applied) {
        assert_eq!(a.through().0, self.applied + 1);
        self.applied += 1;
    }
}
