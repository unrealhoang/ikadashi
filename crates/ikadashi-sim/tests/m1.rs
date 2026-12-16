//! Fixed, replayable ME-1 histories. Run with --nocapture --test-threads=1.
use ikadashi_machine::{Command, Coordinator, Image, Outcome, WriteId};
use raft::eraftpb::{Entry, EntryType, Message, MessageType};
use raft::{Config, GetEntriesContext, RawNode, Ready, StateRole, Storage, storage::MemStorage};
use std::collections::VecDeque;

#[test]
fn connected_follower_waits_for_coalesced_receipt() {
    let mut g = Group::elected();
    g.nodes[1].pause = true;
    g.nodes[0].pause = true;
    g.isolated = Some(3);
    g.propose(1, 7);
    // An immediate append reached 2 before even the leader flushed.
    assert_eq!(g.nodes[1].read(2).data.as_ref(), &[7]);
    assert!(g.nodes[0].visible > g.nodes[0].known);
    g.resume(1);
    g.propose(1, 8);
    g.tick(1);
    assert_eq!(g.nodes[1].read(3).data.as_ref(), &[8]);
    assert_eq!(g.nodes[1].visible - g.nodes[1].known, 2);
    assert_eq!(g.matched(2), 1);
    assert_eq!(g.nodes[0].machine.applied(), 1);

    let follower = &mut g.nodes[1];
    follower.flush();
    g.drive();
    assert_eq!(g.matched(2), 1);
    assert!(g.nodes[1].wire.is_empty());
    g.nodes[1].notify();
    g.nodes[1].acknowledge();
    assert!(!g.nodes[1].deferred.is_empty());
    assert!(g.nodes[1].wire.is_empty());
    // Acknowledging RawNode does not itself hand off the response.
    assert_eq!(g.matched(2), 1);
    g.resume(2);
    assert_eq!(g.matched(2), 3);
    g.heal(1);
    g.check(&[0, 7, 8]);
}

#[test]
#[should_panic(expected = "deferred handoff before observed durability")]
fn early_success_is_detected_at_the_transport_boundary() {
    let mut g = Group::elected();
    g.nodes[1].pause = true;
    g.propose(1, 7);
    let follower = &mut g.nodes[1];
    let (need, msg) = follower.deferred.pop_front().unwrap();
    assert_eq!(msg.get_msg_type(), MessageType::MsgAppendResponse);
    assert!(!msg.reject);
    follower.handoff(need, msg);
}

#[test]
fn full_storage_drains_while_second_ready_is_held() {
    let mut g = Group::elected();
    g.nodes[1].pause = true;
    g.nodes[1].slots = 1;
    g.isolated = Some(3);
    g.propose(1, 4);
    g.propose(1, 5);
    let n = &mut g.nodes[1];
    assert!(n.held.is_some());
    assert!(!n.machine.can_step());
    assert_eq!(n.raw.store().last_index().unwrap(), 2);
    n.flush();
    n.notify();
    assert!(n.held.is_some());
    n.race = true;
    g.resume(2);
    assert!(!g.nodes[1].race);
    g.heal(1);
    g.check(&[0, 4, 5]);
}

#[test]
fn quorum_replaces_an_isolated_leaders_request() {
    let mut g = Group::elected();
    g.isolated = Some(3);
    g.propose(1, 64);
    assert_eq!(g.nodes[0].machine.applied(), 2);
    g.heal(1);
    g.isolated = Some(1);
    // Two attempts at the same request lose to a no-op and a different command.
    g.propose(1, 9);
    g.propose(1, 9);
    let lost = g.nodes[0].read(4);
    assert_eq!(lost.data.as_ref(), &[9]);
    assert_eq!(g.nodes[0].machine.lookup(&decode(&lost)), Outcome::Unknown);
    g.elect(2);
    g.propose(2, 2);
    assert_eq!(g.nodes[1].machine.applied(), 4);
    g.heal(2);
    g.check(&[0, 64, 0, 2]);
    for n in &g.nodes {
        assert!(n.read(4).term > lost.term);
        assert_eq!(n.machine.lookup(&decode(&lost)), Outcome::Unknown);
    }
}

// One byte identifies the request and its deterministic fan-out. Zero is
// reserved for the fixture's silent no-op, never submitted by a client.
fn decode(e: &Entry) -> Command {
    assert_eq!(e.get_entry_type(), EntryType::EntryNormal);
    let request = match e.data.as_ref() {
        [] => 0,
        [n @ 1..=64] => u64::from(*n),
        _ => panic!("unexpected command"),
    };
    Command {
        request,
        outputs: (0..request).map(|i| request * 100 + i).collect(),
    }
}

struct Node {
    raw: RawNode<MemStorage>,
    machine: Coordinator,
    held: Option<Ready>,
    slots: u64,
    pause: bool,
    race: bool,
    visible: u64,
    durable: u64,
    known: u64,
    ack: u64,
    // Independent full-history oracle, indexed by Ready number.
    need: Vec<u64>,
    deferred: VecDeque<(u64, Message)>,
    wire: VecDeque<Message>,
    delivered: VecDeque<(u64, Entry)>,
    through: u64,
}

impl Node {
    fn new(id: u64) -> Self {
        let cfg = Config {
            id,
            heartbeat_tick: 1,
            election_tick: 10,
            ..Default::default()
        };
        let store = MemStorage::new_with_conf_state((vec![1, 2, 3], vec![]));
        let logger = slog::Logger::root(slog::Discard, slog::o!());
        Self {
            raw: RawNode::new(&cfg, store, &logger).unwrap(),
            // Eight positions maximum in these schedules, plus headroom
            // for outstanding batches. No consumer progress is required.
            machine: Coordinator::recover(1, Image::default().into(), 0, 1024),
            held: None,
            slots: 8,
            pause: false,
            race: false,
            visible: 0,
            durable: 0,
            known: 0,
            ack: 0,
            need: vec![0],
            deferred: VecDeque::new(),
            wire: VecDeque::new(),
            delivered: VecDeque::new(),
            through: 0,
        }
    }

    fn read(&self, index: u64) -> Entry {
        self.raw
            .store()
            .entries(index, index + 1, None, GetEntriesContext::empty(false))
            .unwrap()
            .remove(0)
    }

    fn flush(&mut self) {
        self.durable = self.visible;
        println!("n{} flush w{}", self.raw.raft.id, self.durable);
    }

    fn notify(&mut self) {
        self.known = self.durable;
        println!("n{} observe w{}", self.raw.raft.id, self.known);
        self.machine.persist(1, WriteId(self.known));
    }

    fn acknowledge(&mut self) {
        assert!(self.held.is_none());
        let high = self.machine.deferred_through();
        let oracle = self.need.iter().take_while(|&&w| w <= self.known).count() - 1;
        assert_eq!(high, oracle as u64);
        if high > self.ack {
            println!("n{} acknowledge r{high}", self.raw.raft.id);
            self.raw.on_persist_ready(high);
            self.ack = high;
        }
    }

    fn handoff(&mut self, number: u64, msg: Message) {
        assert!(
            self.need[number as usize] <= self.known,
            "deferred handoff before observed durability"
        );
        assert!(number <= self.ack);
        println!(
            "n{} handoff r{number} {:?} index={} to {}",
            msg.from,
            msg.get_msg_type(),
            msg.index,
            msg.to
        );
        self.wire.push_back(msg);
    }

    fn acquire(&mut self) {
        // The dedicated Ready slot remains available even when all write
        // slots are occupied. Only flush/notify is needed to free one.
        assert!(self.machine.can_step() && self.held.is_none());
        let mut rd = self.raw.ready();
        assert!(rd.snapshot().is_empty() && rd.read_states().is_empty());
        assert_eq!(rd.number(), self.need.len() as u64);
        let writes = rd.hs().is_some() || !rd.entries().is_empty();
        let committed = rd.take_committed_entries();
        let count: usize = committed.iter().map(|e| decode(e).outputs.len()).sum();
        assert!(self.machine.acquire(writes.then_some(count), true));
        let r = rd.number();
        assert_eq!(self.machine.immediate().unwrap().0, r);
        for msg in rd.take_messages() {
            println!(
                "n{} immediate r{r} {:?} to {}",
                msg.from,
                msg.get_msg_type(),
                msg.to
            );
            self.wire.push_back(msg);
        }
        for e in committed {
            assert_eq!(e.index, self.through + 1);
            self.through = e.index;
            println!("n{} r{r} delivered {}", self.raw.raft.id, e.index);
            self.delivered.push_back((r, e));
        }
        self.held = Some(rd);
    }

    fn release(&mut self) -> bool {
        let mut rd = self.held.take().unwrap();
        let r = rd.number();
        let id = self.raw.raft.id;
        if rd.hs().is_some() || !rd.entries().is_empty() {
            if self.visible - self.durable == self.slots {
                println!("n{id} full, hold r{r}");
                self.held = Some(rd);
                return false;
            }
            {
                let mut store = self.raw.store().wl();
                if !rd.entries().is_empty() {
                    store.append(rd.entries()).unwrap();
                }
                if let Some(hs) = rd.hs() {
                    store.set_hardstate(hs.clone());
                }
            }
            for e in rd.entries() {
                assert_eq!(&self.read(e.index), e);
                println!("n{id} read back {}@{} {:?}", e.index, e.term, e.data);
            }
            if let Some(last) = rd.entries().last() {
                assert_eq!(self.raw.store().last_index().unwrap(), last.index);
            }
            if let Some(hs) = rd.hs() {
                assert_eq!(&self.raw.store().initial_state().unwrap().hard_state, hs);
            }
            self.visible += 1;
            assert!(self.machine.visible(1, WriteId(self.visible)));
            println!("n{id} visible w{}", self.visible);
            if self.race {
                self.flush();
                self.notify();
                self.race = false;
            }
        }
        self.deferred
            .extend(rd.take_persisted_messages().into_iter().map(|m| (r, m)));
        self.raw.advance_append_async(rd);
        self.need.push(self.visible);
        assert!(self.machine.release(self.through));
        println!("n{id} release r{r} needs w{}", self.visible);
        true
    }

    fn poll(&mut self) -> bool {
        let mut changed = false;
        if !self.pause && self.known < self.visible {
            self.flush();
            self.notify();
            changed = true;
        }
        if self.held.is_none() && self.raw.has_ready() {
            self.acquire();
            changed = true;
        }
        if self.held.is_some() {
            if !self.release() {
                return changed;
            }
            changed = true;
        }
        self.acknowledge();
        while self.deferred.front().is_some_and(|(r, _)| *r <= self.ack) {
            let (r, msg) = self.deferred.pop_front().unwrap();
            self.handoff(r, msg);
            changed = true;
        }
        while self.delivered.front().is_some_and(|(r, _)| *r <= self.ack) {
            let (_, e) = self.delivered.pop_front().unwrap();
            assert_eq!(self.read(e.index), e);
            assert!(self.machine.submit(e.index));
            assert_eq!(self.machine.applied() + 1, e.index);
            self.machine.completed(1, e.index, &[decode(&e)]);
            assert_eq!(self.machine.applied(), e.index);
            self.raw.advance_apply_to(self.machine.applied());
            println!("n{} applied {}", self.raw.raft.id, e.index);
            changed = true;
        }
        changed
    }
}

struct Group {
    nodes: [Node; 3],
    isolated: Option<u64>,
    inbox: VecDeque<Message>,
}

impl Group {
    fn elected() -> Self {
        let mut g = Self {
            nodes: [1, 2, 3].map(Node::new),
            isolated: None,
            inbox: VecDeque::new(),
        };
        g.elect(1);
        g.check(&[0]);
        g
    }

    fn drive(&mut self) {
        for _ in 0..512 {
            let mut changed = false;
            for n in &mut self.nodes {
                changed |= n.poll();
                self.inbox.extend(n.wire.drain(..));
            }
            for _ in 0..self.inbox.len() {
                let m = self.inbox.pop_front().unwrap();
                if self.isolated == Some(m.from) || self.isolated == Some(m.to) {
                    continue;
                }
                let n = &mut self.nodes[m.to as usize - 1];
                if !n.machine.can_step() {
                    self.inbox.push_back(m);
                    continue;
                }
                println!(
                    "n{} step {:?} from {} index={}",
                    m.to,
                    m.get_msg_type(),
                    m.from,
                    m.index
                );
                n.raw.step(m).unwrap();
                changed = true;
            }
            if !changed {
                return;
            }
        }
        panic!("schedule failed to quiesce");
    }

    fn elect(&mut self, id: usize) {
        let n = &mut self.nodes[id - 1];
        assert!(n.machine.can_step());
        assert!(n.raw.store().last_index().unwrap() < 8);
        n.raw.campaign().unwrap();
        self.drive();
        assert_eq!(self.nodes[id - 1].raw.raft.state, StateRole::Leader);
    }

    fn propose(&mut self, id: usize, request: u8) {
        let n = &mut self.nodes[id - 1];
        assert!(n.machine.can_step());
        assert!((1..=64).contains(&request));
        assert!(n.raw.store().last_index().unwrap() < 8);
        n.raw.propose(vec![], vec![request]).unwrap();
        self.drive();
    }

    fn matched(&self, id: u64) -> u64 {
        self.nodes[0].raw.raft.prs().get(id).unwrap().matched
    }

    fn resume(&mut self, id: usize) {
        self.nodes[id - 1].pause = false;
        self.drive();
    }

    fn tick(&mut self, id: usize) {
        let n = &mut self.nodes[id - 1];
        assert!(n.machine.can_step());
        n.raw.tick();
        self.drive();
    }

    fn heal(&mut self, leader: usize) {
        self.isolated = None;
        for _ in 0..4 {
            self.tick(leader);
        }
    }

    fn check(&self, expected: &[u8]) {
        assert!(self.inbox.is_empty());
        for n in &self.nodes {
            assert!(n.held.is_none() && n.delivered.is_empty() && n.deferred.is_empty());
            assert_eq!(n.raw.raft.raft_log.committed, expected.len() as u64);
            assert_eq!(n.raw.raft.raft_log.applied, expected.len() as u64);
            let mut next = 1;
            for (i, &request) in expected.iter().enumerate() {
                let index = i as u64 + 1;
                let e = n.read(index);
                assert_eq!(e, self.nodes[0].read(index));
                if request == 0 {
                    assert!(e.data.is_empty());
                    continue;
                }
                assert_eq!(e.data.as_ref(), &[request]);
                let end = next + u64::from(request);
                assert_eq!(
                    n.machine.lookup(&decode(&e)),
                    Outcome::Executed((next..end).collect())
                );
                for id in next..end {
                    assert_eq!(
                        n.machine.retry(id),
                        Some(u64::from(request) * 100 + id - next)
                    );
                }
                next = end;
            }
            assert_eq!(n.machine.retry(next), None);
        }
    }
}
