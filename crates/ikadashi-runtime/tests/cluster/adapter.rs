use super::Set;
use ikadashi_runtime::*;
use raft::{
    Config, RawNode, StateRole,
    eraftpb::{Entry, EntryType, HardState, Message},
    storage::MemStorage,
};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

// Private fixture format. Only the key needs a length, the value occupies the tail.
pub(super) fn encode(Request(id, Set(key, value)): &Request<Set>) -> Vec<u8> {
    let mut bytes = id.0.to_be_bytes().to_vec();
    bytes.extend((key.len() as u64).to_be_bytes());
    bytes.extend(key.as_bytes());
    bytes.extend(value.as_bytes());
    bytes
}

fn decode(bytes: &[u8]) -> Request<Set> {
    let id = u64::from_be_bytes(bytes[..8].try_into().unwrap());
    let len = u64::from_be_bytes(bytes[8..16].try_into().unwrap());
    let (key, value) = std::str::from_utf8(&bytes[16..])
        .unwrap()
        .split_at(len as usize);
    Request(RequestId(id), Set(key.into(), value.into()))
}

pub(super) struct Delta(pub(super) Vec<Entry>, pub(super) Option<HardState>);

pub(super) struct Voter {
    raw: RawNode<MemStorage>,
    leader: Rc<Cell<bool>>,
    applied: Rc<Cell<u64>>,
    deadline: i64,
    serial: u64,
    reads: BTreeMap<Vec<u8>, Barrier>,
}

impl Voter {
    pub(super) fn new(
        id: u64,
        store: MemStorage,
        leader: Rc<Cell<bool>>,
        applied: Rc<Cell<u64>>,
    ) -> Self {
        // Singleton ranges remove election jitter. Stagger voters to break ties.
        let min = 10 + 2 * (id as usize - 1);
        let config = Config {
            id,
            heartbeat_tick: 1,
            election_tick: 10,
            min_election_tick: min,
            max_election_tick: min + 1,
            ..Config::default()
        };
        let log = slog::Logger::root(slog::Discard, slog::o!());
        Self {
            raw: RawNode::new(&config, store, &log).unwrap(),
            leader,
            applied,
            deadline: 1,
            serial: 0,
            reads: BTreeMap::new(),
        }
    }
}

impl Consensus<Set> for Voter {
    type Write = Delta;
    type Message = Message;

    fn propose(&mut self, req: Request<Set>) {
        assert!(self.leader.get());
        self.raw.propose(vec![], encode(&req)).unwrap();
    }
    fn read_index(&mut self, barrier: Barrier) {
        self.serial += 1;
        let context = format!("{}/{}", self.raw.raft.id, self.serial).into_bytes();
        self.reads.insert(context.clone(), barrier);
        self.raw.read_index(context);
    }
    fn poll_timeout(&self) -> Option<Instant> {
        Some(Instant::from_nanos(self.deadline))
    }
    fn handle_timeout(&mut self, now: Instant) {
        assert_eq!(Some(now), self.poll_timeout());
        self.deadline += 1;
        self.raw.tick();
    }
    fn receive(&mut self, msg: Message) {
        self.raw.step(msg).unwrap();
    }

    fn ready(&mut self) -> Option<Ready<'_, Set, Delta, Message>> {
        if !self.raw.has_ready() {
            return None;
        }
        let mut rd = self.raw.ready();
        assert!(rd.snapshot().is_empty());
        if self
            .leader
            .replace(self.raw.raft.state == StateRole::Leader)
            && !self.leader.get()
        {
            self.reads.clear();
        }
        for state in rd.take_read_states() {
            if let Some(barrier) = self.reads.remove(&state.request_ctx) {
                barrier.resolve(Index(state.index));
            }
        }
        let entries = rd.take_entries();
        let write =
            (!entries.is_empty() || rd.hs().is_some()).then(|| Delta(entries, rd.hs().cloned()));
        Some(Ready {
            id: ReadyId(rd.number()),
            write,
            immediate: rd.take_messages(),
            deferred: rd.take_persisted_messages(),
            committed: rd
                .take_committed_entries()
                .into_iter()
                .map(|e| {
                    assert_eq!(e.get_entry_type(), EntryType::EntryNormal);
                    (
                        Index(e.index),
                        (!e.data.is_empty()).then(|| decode(&e.data)),
                    )
                })
                .collect(),
            advance: Box::new(move |_| self.raw.advance_append_async(rd)),
        })
    }
    fn persisted(&mut self, p: Persisted) {
        self.raw.on_persist_ready(p.through().0);
    }
    fn applied(&mut self, p: Applied) {
        let index = p.through().0;
        self.raw.advance_apply_to(index);
        self.applied.set(index);
    }
}
