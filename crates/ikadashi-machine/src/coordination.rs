//! One fixed stream. The host serializes calls and supplies truthful participant
//! evidence, including certified committed cuts and fenced recovery generations.
use super::{ReadyId, ReadyPrefix, WriteId};
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::sync::Arc;
use alloc::vec::Vec;

/// Fixture command. The input specifies all deterministic event payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Stable client identity.
    pub request: u64,
    /// Ordered payloads, possibly empty.
    pub outputs: Vec<u64>,
}

/// Gateway decision independent of consumer availability.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No matching observed execution.
    Unknown,
    /// Request ID reused with different content.
    Conflict,
    /// Original sequential event IDs.
    Executed(Vec<u64>),
}

/// A complete immutable cut for the fixture market, including the outbox.
#[derive(Clone, Debug, Default)]
pub struct Image {
    index: u64,
    results: BTreeMap<u64, (Vec<u64>, Vec<u64>)>,
    last: u64,
    covered: u64,
    pending: BTreeMap<u64, u64>,
}
impl Image {
    /// Last included committed index.
    pub fn index(&self) -> u64 {
        self.index
    }
    fn apply(&mut self, c: &Command) {
        self.index += 1;
        // Duplicate and conflicting retries leave the original outcome intact.
        self.results.entry(c.request).or_insert_with(|| {
            let mut ids = Vec::new();
            for &payload in &c.outputs {
                self.last += 1;
                self.pending.insert(self.last, payload);
                ids.push(self.last);
            }
            (c.outputs.clone(), ids)
        });
    }
}

#[derive(Debug)]
enum Batch {
    Empty,
    Awaiting(usize),
    Visible(usize),
}

/// ME-1 eligibility decisions. Storage and engine mutations happen in the host.
#[derive(Debug)]
pub struct Coordinator {
    epoch: u64,
    batch: Option<Batch>,
    visible: WriteId,
    known: WriteId,
    ready: u64,
    prefix: ReadyPrefix,
    commits: VecDeque<(u64, u64)>,
    eligible: u64,
    submitted: u64,
    state: Arc<Image>,
    receipts: BTreeSet<u64>,
    stable: u64,
    installing: Option<Arc<Image>>,
    capacity: usize,
    reservations: VecDeque<(u64, usize)>,
    replay: u64,
}
impl Coordinator {
    /// Start after physical writer fencing and validation of the durable
    /// snapshot and committed suffix. Write IDs restart at one for new writes.
    pub fn recover(epoch: u64, image: Arc<Image>, committed: u64, capacity: usize) -> Self {
        assert!(image.index <= committed);
        Self {
            epoch,
            batch: None,
            visible: WriteId(0),
            known: WriteId(0),
            ready: 0,
            prefix: ReadyPrefix::default(),
            commits: VecDeque::new(),
            eligible: committed,
            submitted: image.index,
            stable: image.index,
            state: image,
            receipts: BTreeSet::new(),
            installing: None,
            capacity,
            reservations: VecDeque::new(),
            replay: committed,
        }
    }
    /// Raft-classified immediate messages may leave while this batch is held.
    pub fn immediate(&self) -> Option<ReadyId> {
        self.batch.as_ref().map(|_| ReadyId(self.ready + 1))
    }

    /// Ordinary Raft mutations outside Ready and recovery.
    pub fn can_step(&self) -> bool {
        self.batch.is_none() && self.installing.is_none() && self.applied() >= self.replay
    }

    /// Reserve before acquisition. Some(n) bounds new output obligations
    /// from this write. None denotes an empty Ready. Host capacity covers
    /// storage admission, pending batches and transport buffers.
    pub fn acquire(&mut self, write: Option<usize>, capacity: bool) -> bool {
        let reserved: usize = self.reservations.iter().map(|&(_, n)| n).sum();
        if !capacity
            || !self.can_step()
            || write.unwrap_or(0)
                > self
                    .capacity
                    .saturating_sub(self.state.pending.len() + reserved)
        {
            return false;
        }
        self.batch = Some(write.map_or(Batch::Empty, Batch::Awaiting));
        true
    }
    /// Successful synchronous read visibility of one atomic mutation.
    pub fn visible(&mut self, epoch: u64, id: WriteId) -> bool {
        let Some(Batch::Awaiting(n)) = self.batch else {
            return false;
        };
        if epoch != self.epoch || id.0 != self.visible.0 + 1 {
            return false;
        }
        self.visible = id;
        self.batch = Some(Batch::Visible(n));
        true
    }
    /// Async advancement. The host folds Raft's committed work through
    /// this index into the batch, including any additional advancement work.
    pub fn release(&mut self, committed: u64) -> bool {
        let previous = self.commits.back().map_or(self.eligible, |&(_, i)| i);
        if committed < previous {
            return false;
        }
        let write = match self.batch {
            Some(Batch::Empty) => None,
            Some(Batch::Visible(n)) => {
                self.reservations.push_back((committed, n));
                Some(self.visible)
            }
            _ => return false,
        };
        self.batch = None;
        self.ready += 1;
        self.prefix.release(ReadyId(self.ready), write);
        self.commits.push_back((self.ready, committed));
        self.refresh();
        true
    }
    /// Cumulative durability can arrive between visibility and release.
    pub fn persist(&mut self, epoch: u64, id: WriteId) {
        if epoch == self.epoch && id <= self.visible && id > self.known {
            self.known = id;
            self.refresh();
        }
    }
    fn refresh(&mut self) {
        self.prefix.observe(self.known);
        while let Some(&(r, i)) = self.commits.front() {
            if r > self.deferred_through() {
                break;
            }
            self.eligible = i;
            self.commits.pop_front();
        }
    }
    /// Persistence acknowledgement and deferred message upper bound.
    pub fn deferred_through(&self) -> u64 {
        self.prefix.eligible().map_or(0, |r| r.0)
    }
    /// Admit one contiguous entry with a two-entry execution window.
    pub fn submit(&mut self, index: u64) -> bool {
        if self.installing.is_some()
            || index != self.submitted + 1
            || index > self.eligible
            || index - self.applied() > 2
        {
            return false;
        }
        self.submitted = index;
        true
    }
    /// Observe the engine's contiguous result batch from the committed log.
    pub fn completed(&mut self, epoch: u64, through: u64, entries: &[Command]) {
        if epoch != self.epoch
            || through > self.submitted
            || through <= self.applied()
            || through - self.applied() != entries.len() as u64
        {
            return;
        }
        for c in entries {
            Arc::make_mut(&mut self.state).apply(c);
        }
        while self
            .reservations
            .front()
            .is_some_and(|&(i, _)| i <= through)
        {
            self.reservations.pop_front();
        }
    }
    /// Maximum application acknowledgement.
    pub fn applied(&self) -> u64 {
        self.state.index
    }
    /// Consult observed results, matching content as well as identity.
    pub fn lookup(&self, c: &Command) -> Outcome {
        match self.state.results.get(&c.request) {
            None => Outcome::Unknown,
            Some((payloads, ids)) if *payloads == c.outputs => Outcome::Executed(ids.clone()),
            _ => Outcome::Conflict,
        }
    }
    /// Original immutable payload for first delivery or retry.
    pub fn retry(&self, id: u64) -> Option<u64> {
        self.state.pending.get(&id).copied()
    }
    /// Individual durable downstream effect receipt. Only retire a prefix.
    pub fn confirm(&mut self, id: u64) {
        if self.state.pending.contains_key(&id) {
            self.receipts.insert(id);
        }
        while self.receipts.remove(&(self.state.covered + 1)) {
            let state = Arc::make_mut(&mut self.state);
            state.covered += 1;
            state.pending.remove(&state.covered);
        }
    }
    /// Freeze a consistent observed cut.
    pub fn capture(&self) -> Arc<Image> {
        self.state.clone()
    }
    /// Host validated and atomically persisted this local capture.
    pub fn snapshot_durable(&mut self, epoch: u64, image: &Image) -> bool {
        if epoch != self.epoch || image.index <= self.stable || image.index > self.applied() {
            return false;
        }
        self.stable = image.index;
        true
    }
    /// Both results and all outstanding payloads are in the durable cut.
    pub fn compact_through(&self) -> u64 {
        self.stable
    }
    /// Begin exclusive drain with a certified image from this stream.
    pub fn fence(&mut self, image: Arc<Image>) -> bool {
        if !self.can_step() || self.known != self.visible {
            return false;
        }
        self.installing = Some(image);
        true
    }
    /// Only a newer cut covering the durable commit can replace the journal.
    pub fn installable(&self) -> bool {
        self.submitted == self.applied()
            && self
                .installing
                .as_ref()
                .is_some_and(|i| i.index > self.applied() && i.index >= self.eligible)
    }
    /// Return the cut for atomic publication, remaining fenced until recover.
    /// An obsolete candidate is discarded once all preceding work drains.
    pub fn finish_drain(&mut self) -> Option<Arc<Image>> {
        if self.submitted != self.applied() {
            return None;
        }
        if !self.installable() {
            self.installing = None;
            return None;
        }
        self.installing.clone()
    }
}
