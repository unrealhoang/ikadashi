mod adapter;
use crate::kv::{Kv, Set};
use adapter::{Delta, Voter, encode};
use ikadashi_runtime::{Fault, Flush, Outcome, Request, Runtime, Storage, Transport};
use raft::{
    GetEntriesContext, Storage as _,
    eraftpb::{Message, MessageType},
    storage::MemStorage,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc::{Receiver, TryRecvError},
};

#[derive(Clone)]
struct Disk {
    visible: MemStorage,
    pending: Rc<RefCell<Vec<Flush>>>,
}

impl Storage<Delta> for Disk {
    type Permit = ();
    fn reserve(&mut self) -> Option<()> {
        Some(())
    }
    fn stage(&mut self, _: (), Delta(entries, hs): Delta, receipt: Flush) -> Result<(), Fault> {
        let mut store = self.visible.wl();
        store.append(&entries).map_err(|_| Fault)?;
        if let Some(hs) = hs {
            store.set_hardstate(hs);
        }
        self.pending.borrow_mut().push(receipt);
        Ok(())
    }
}

#[derive(Default, Clone)]
struct Wire(Rc<RefCell<Vec<Message>>>);
impl Transport<Message> for Wire {
    fn send(&mut self, msg: Message) {
        self.0.borrow_mut().push(msg);
    }
}

struct Replica {
    host: Runtime<Kv, Voter, Disk, Wire>,
    disk: Disk,
    held: bool,
    leader: Rc<Cell<bool>>,
    applied: Rc<Cell<u64>>,
    acked: bool,
}

pub(super) struct Cluster {
    nodes: [Replica; 3],
    wire: Wire,
    isolated: Option<u64>,
    trace: Vec<String>,
}

impl Cluster {
    pub(super) fn elected() -> Self {
        let wire = Wire::default();
        let nodes = [1, 2, 3].map(|id| {
            let visible = MemStorage::new_with_conf_state((vec![1, 2, 3], vec![]));
            let disk = Disk {
                visible: visible.clone(),
                pending: Rc::default(),
            };
            let leader = Rc::default();
            let applied = Rc::default();
            let voter = Voter::new(id, visible, Rc::clone(&leader), Rc::clone(&applied));
            let host = Runtime::new(Kv::default(), voter, disk.clone(), wire.clone());
            Replica {
                host,
                disk,
                leader,
                applied,
                held: false,
                acked: false,
            }
        });
        let mut g = Self {
            nodes,
            wire,
            isolated: None,
            trace: vec![],
        };
        g.elect(1);
        g
    }
    fn node(&mut self, id: u64) -> &mut Replica {
        &mut self.nodes[id as usize - 1]
    }

    // One host turn per voter, then one network round. No wall-clock waits.
    fn drain(&mut self) {
        for _ in 0..256 {
            let mut progress = false;
            for (i, n) in self.nodes.iter_mut().enumerate() {
                progress |= n.host.drive().unwrap();
                if !n.held {
                    for receipt in n.disk.pending.borrow_mut().drain(..) {
                        self.trace.push(format!("flush {}", i + 1));
                        receipt.durable();
                        progress = true;
                    }
                }
            }
            let mut messages = self.wire.0.take();
            // Normalize peer map iteration while keeping each link FIFO.
            messages.sort_by_key(|m| (m.from, m.to));
            for msg in messages {
                progress = true;
                let drop = self.isolated == Some(msg.from) || self.isolated == Some(msg.to);
                self.trace.push(format!(
                    "{} -> {} {:?} term={} index={} commit={} ctx={:?} drop={drop}",
                    msg.from,
                    msg.to,
                    msg.get_msg_type(),
                    msg.term,
                    msg.index,
                    msg.commit,
                    msg.context
                ));
                if msg.get_msg_type() == MessageType::MsgAppendResponse && !msg.reject {
                    self.node(msg.from).acked = true;
                }
                if !drop {
                    self.node(msg.to).host.receive(msg).unwrap();
                }
            }
            if !progress {
                return;
            }
        }
        panic!("cluster failed to settle");
    }

    fn tick(&mut self) {
        let now = self
            .nodes
            .iter()
            .filter_map(|n| n.host.poll_timeout())
            .min()
            .unwrap();
        self.trace.push(format!("tick {now:?}"));
        for n in &mut self.nodes {
            n.host.handle_timeout(now).unwrap();
        }
        self.drain();
    }
    pub(super) fn elect(&mut self, id: u64) {
        for _ in 0..32 {
            self.tick();
            if self.node(id).leader.get() {
                return;
            }
        }
        panic!("no election for {id}");
    }
    pub(super) fn isolate(&mut self, id: u64) {
        self.isolated = Some(id);
    }
    pub(super) fn heal(&mut self) {
        self.isolated = None;
        self.tick();
    }
    pub(super) fn hold(&mut self, id: u64) {
        let n = self.node(id);
        n.acked = false;
        n.held = true;
    }
    pub(super) fn release(&mut self, id: u64) {
        let n = self.node(id);
        assert!(!n.disk.pending.borrow().is_empty());
        n.held = false;
        self.drain();
    }
    pub(super) fn acked(&mut self, id: u64) -> bool {
        self.node(id).acked
    }
    pub(super) fn staged(&mut self, id: u64, req: &Request<Set>) -> bool {
        let s = &self.node(id).disk.visible;
        let bytes = encode(req);
        s.entries(
            1,
            s.last_index().unwrap() + 1,
            None,
            GetEntriesContext::empty(false),
        )
        .unwrap()
        .iter()
        .any(|e| e.data.as_ref() == bytes)
    }
    pub(super) fn submit(&mut self, id: u64, req: &Request<Set>) {
        self.trace.push(format!("submit {id} {req:?}"));
        self.node(id).host.propose(req.clone()).unwrap();
        self.drain();
    }
    pub(super) fn outcome(&self, id: u64, req: &Request<Set>) -> Outcome<'_, ()> {
        self.nodes[id as usize - 1].host.outcome(req)
    }
    pub(super) fn read(&mut self, id: u64) -> Receiver<Option<String>> {
        let rx = self.node(id).host.read("color".into()).unwrap();
        assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
        self.drain();
        rx
    }
    pub(super) fn get(&mut self, id: u64) -> String {
        let value = self.read(id).try_recv().unwrap().unwrap();
        self.trace.push(format!("get {id} {value}"));
        value
    }
    pub(super) fn check_convergence(&self, retry: &Request<Set>) {
        let mut reference = None;
        for n in &self.nodes {
            let store = &n.disk.visible;
            let last = store.last_index().unwrap();
            assert_eq!(n.applied.get(), last);
            let log = store
                .entries(1, last + 1, None, GetEntriesContext::empty(false))
                .unwrap();
            let bytes = encode(retry);
            assert_eq!(log.iter().filter(|e| e.data.as_ref() == bytes).count(), 2);
            assert_eq!(&log, reference.get_or_insert_with(|| log.clone()));
        }
    }
    pub(super) fn trace(self) -> Vec<String> {
        self.trace
    }
}
