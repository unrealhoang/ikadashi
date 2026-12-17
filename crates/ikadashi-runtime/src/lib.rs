//! Experimental, single-owner ME-1 host. Drive one bounded turn at a time.
//! No executor or wire format is required. See docs/participants.md.
#![forbid(unsafe_code)]
mod ports;
use ikadashi_machine::ReadyPrefix;
pub use ikadashi_machine::{ReadyId, WriteId};
pub use ports::*;
/// Absolute time on a caller-defined timeline, shared with the consensus adapter.
pub use sans_io_time::Instant;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
};

/// Gateway lookup by request identity and canonical content.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<'a, R> {
    /// No observed matching outcome yet.
    Unknown,
    /// This ID already identifies different content.
    Conflict,
    /// Original result, including on retry.
    Executed(&'a R),
}

/// B1. A complete application cut. Clone must isolate subsequent mutations.
#[derive(Clone)]
#[allow(missing_debug_implementations)] // Avoid requiring Debug on application data and participants.
pub struct Image<A: Application> {
    app: A,
    applied: Index,
    results: BTreeMap<RequestId, (A::Command, A::Reply)>,
    events: VecDeque<(EventId, A::Event)>,
    last: u64,
}
impl<A: Application> Image<A> {
    /// Last included applied index.
    pub fn index(&self) -> Index {
        self.applied
    }
}
/// B1/B2. Bind the cut to group, term, membership and compatible recovery
/// metadata. Atomic persistence, validation and old-writer exclusion are external.
pub trait Snapshots<A: Application> {
    /// Transfer an isolated cut for background construction.
    fn capture(&mut self, cut: Image<A>);
    /// Load only a certified durable generation after draining the previous host.
    fn restore(&mut self) -> Result<Image<A>, Fault>;
}

struct Pending<A: Application> {
    query: A::Query,
    barrier: Receiver<Index>,
    index: Option<Index>,
    reply: Sender<A::Value>,
}
struct Batch<C, M> {
    id: ReadyId,
    deferred: Vec<M>,
    entries: Vec<(Index, Option<Request<C>>)>,
}

/// The gateway and host for one group lifetime. Dropping it disconnects old receipts.
/// Start at genesis or use a validated cut with matching participant state.
#[allow(missing_debug_implementations)] // Avoid requiring Debug on application data and participants.
pub struct Runtime<A: Application, C: Consensus<A::Command>, S, T> {
    state: Image<A>,
    consensus: C,
    storage: S,
    transport: T,
    prefix: ReadyPrefix,
    batches: VecDeque<Batch<A::Command, C::Message>>,
    released: u64,
    written: u64,
    observed: u64,
    tx: Sender<Result<WriteId, Fault>>,
    rx: Receiver<Result<WriteId, Fault>>,
    reads: Vec<Pending<A>>,
    last_timeout: Option<Instant>,
    stopped: bool,
}

impl<A: Application, C: Consensus<A::Command>, S: Storage<C::Write>, T: Transport<C::Message>>
    Runtime<A, C, S, T>
{
    /// Start an empty history. Use fresh, exclusively owned participants.
    pub fn new(app: A, consensus: C, storage: S, transport: T) -> Self {
        Self::from_cut(
            Image {
                app,
                applied: Index(0),
                results: BTreeMap::new(),
                events: VecDeque::new(),
                last: 0,
            },
            consensus,
            storage,
            transport,
        )
    }
    /// New incarnation. Host must first fence the old writer, validate the cut
    /// and configure Raft to deliver the compatible committed suffix.
    pub fn from_cut(state: Image<A>, consensus: C, storage: S, transport: T) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            state,
            consensus,
            storage,
            transport,
            prefix: ReadyPrefix::default(),
            batches: VecDeque::new(),
            released: 0,
            written: 0,
            observed: 0,
            tx,
            rx,
            reads: Vec::new(),
            last_timeout: None,
            stopped: false,
        }
    }
    fn live(&self) -> Result<(), Fault> {
        if self.stopped { Err(Fault) } else { Ok(()) }
    }
    /// Submit a write. Check outcome separately after driving progress.
    pub fn propose(&mut self, request: Request<A::Command>) -> Result<(), Fault> {
        self.live()?;
        self.consensus.propose(request);
        Ok(())
    }
    /// Results are visible only after observed execution.
    pub fn outcome(&self, request: &Request<A::Command>) -> Outcome<'_, A::Reply> {
        match self.state.results.get(&request.0) {
            Some((cmd, r)) if *cmd == request.1 && !self.stopped => Outcome::Executed(r),
            Some(_) if !self.stopped => Outcome::Conflict,
            _ => Outcome::Unknown,
        }
    }
    /// Start a linearizable read. Drive the host before waiting on the receiver.
    /// A dropped barrier disconnects this query without returning stale data.
    pub fn read(&mut self, query: A::Query) -> Result<Receiver<A::Value>, Fault> {
        self.live()?;
        let (send, barrier) = mpsc::channel();
        let (reply, rx) = mpsc::channel();
        self.consensus.read_index(Barrier(send));
        self.reads.push(Pending {
            query,
            barrier,
            index: None,
            reply,
        });
        Ok(rx)
    }
    /// Deliver an ordinary protocol message.
    pub fn receive(&mut self, msg: C::Message) -> Result<(), Fault> {
        self.live()?;
        self.consensus.receive(msg);
        Ok(())
    }
    /// Poll after every transition. A stopped host has no deadline.
    pub fn poll_timeout(&self) -> Option<Instant> {
        if self.stopped {
            None
        } else {
            self.consensus.poll_timeout()
        }
    }

    /// Supply the actual wake time on the same timeline, then drive pending work.
    /// Ignore backward samples, early wakes and canceled timers. Equal timestamps
    /// may service a newly armed deadline. The adapter owns catch-up policy.
    pub fn handle_timeout(&mut self, now: Instant) -> Result<(), Fault> {
        self.live()?;
        if self.last_timeout.is_some_and(|last| now < last) {
            return Ok(());
        }
        self.last_timeout = Some(now);
        if self.poll_timeout().is_some_and(|deadline| deadline <= now) {
            self.consensus.handle_timeout(now);
        }
        Ok(())
    }
    /// Freeze a command boundary. The service must supply an isolated clone.
    pub fn capture(&self, store: &mut impl Snapshots<A>) -> Result<(), Fault>
    where
        A: Clone,
    {
        self.live()?;
        store.capture(self.state.clone());
        Ok(())
    }
    /// Retry the oldest output. Client results do not depend on consumer progress.
    pub fn publish(&mut self, sink: &mut impl Publisher<A::Event>) -> Result<bool, Fault> {
        self.live()?;
        if let Some((id, event)) = self.state.events.front() {
            if sink.offer(*id, event) {
                self.state.events.pop_front();
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// Observe receipts, process at most one new Ready and resolve eligible reads.
    /// False means no observed progress this turn. Retry when input becomes available.
    /// Fatal errors retire the host, including all outstanding reads.
    pub fn drive(&mut self) -> Result<bool, Fault> {
        self.live()?;
        self.stopped = true;
        let result = self.turn();
        self.stopped = result.is_err();
        if self.stopped {
            self.reads.clear();
        }
        result
    }
    fn turn(&mut self) -> Result<bool, Fault> {
        let mut progress = false;
        while let Ok(receipt) = self.rx.try_recv() {
            self.observed = self.observed.max(receipt?.0);
            progress = true;
        }
        if let Some(permit) = self.storage.reserve() {
            if let Some(batch) = self.consensus.ready() {
                if batch.id.0 != self.released + 1 {
                    return Err(Fault);
                }
                for msg in batch.immediate {
                    self.transport.send(msg);
                }
                let write = if let Some(w) = batch.write {
                    self.written += 1;
                    let id = WriteId(self.written);
                    self.storage.stage(permit, w, Flush(id, self.tx.clone()))?;
                    Some(id)
                } else {
                    None
                };
                (batch.advance)(Visible(()));
                self.released = batch.id.0;
                self.prefix.release(batch.id, write);
                self.batches.push_back(Batch {
                    id: batch.id,
                    deferred: batch.deferred,
                    entries: batch.committed,
                });
                progress = true;
            }
        }
        self.prefix.observe(WriteId(self.observed));
        if let Some(id) = self.prefix.eligible() {
            if self.batches.front().is_some_and(|b| b.id.0 <= id.0) {
                self.consensus.persisted(Persisted(id));
                while self.batches.front().is_some_and(|b| b.id.0 <= id.0) {
                    let batch = self.batches.pop_front().unwrap();
                    for msg in batch.deferred {
                        self.transport.send(msg);
                    }
                    for (index, command) in batch.entries {
                        if index.0 != self.state.applied.0 + 1 {
                            return Err(Fault);
                        }
                        if let Some(Request(key, cmd)) = command {
                            if let std::collections::btree_map::Entry::Vacant(slot) =
                                self.state.results.entry(key)
                            {
                                let result = self.state.app.apply(&cmd);
                                for event in result.events {
                                    self.state.last =
                                        self.state.last.checked_add(1).ok_or(Fault)?;
                                    self.state
                                        .events
                                        .push_back((EventId(self.state.last), event));
                                }
                                slot.insert((cmd, result.reply));
                            }
                        }
                        self.state.applied = index;
                        self.consensus.applied(Applied(index));
                    }
                }
            }
        }
        let mut waiting = Vec::new();
        for mut read in self.reads.drain(..) {
            if read.index.is_none() {
                match read.barrier.try_recv() {
                    Ok(i) => read.index = Some(i),
                    Err(TryRecvError::Disconnected) => continue,
                    Err(TryRecvError::Empty) => {}
                }
            }
            if read.index.is_some_and(|i| i <= self.state.applied) {
                let _ = read.reply.send(self.state.app.query(read.query));
                progress = true;
            } else {
                waiting.push(read);
            }
        }
        self.reads = waiting;
        Ok(progress)
    }
}
