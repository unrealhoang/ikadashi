//! Participant boundaries for a single ME-1 group. See docs/participants.md.

use ikadashi_machine::{ReadyId, WriteId};
use std::sync::mpsc::Sender;

/// Unique within a group across retries and restarts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequestId(pub u64);
/// Raft position, distinct from request, storage and output identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Index(pub u64);
/// Sequential within one stable output stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventId(pub u64);

/// A command with stable identity and canonical content.
#[derive(Debug, Clone)]
pub struct Request<C>(pub RequestId, pub C);

/// One ordered state transition. A silent service can use Infallible as Event.
#[derive(Debug)]
pub struct Transition<R, E> {
    /// Deterministic client result.
    pub reply: R,
    /// Logical outputs in allocation order.
    pub events: Vec<E>,
}

/// A1-A3. Apply atomically and deterministically, without external side effects.
/// Include every time-dependent input in the command. Queries must be pure.
pub trait Application {
    /// Equality must compare all semantically relevant input.
    type Command: Clone + Eq;
    /// Stored for retries.
    type Reply: Clone;
    /// Read-only request.
    type Query;
    /// Value from a consistent view.
    type Value;
    /// Immutable, replayable output.
    type Event: Clone;
    /// Finish one transition before returning.
    fn apply(&mut self, command: &Self::Command) -> Transition<Self::Reply, Self::Event>;
    /// Observe state synchronously at a command boundary.
    fn query(&self, query: Self::Query) -> Self::Value;
}

/// A durable prefix notification. The runtime binds the write and incarnation.
/// S3-S4. Consume only after the entire prefix survives the declared failure model.
/// A later receipt can subsume an earlier one.
///
/// ```compile_fail
/// use ikadashi_runtime::Flush;
/// fn duplicate(f: Flush) { f.durable(); f.durable(); }
/// ```
#[must_use]
#[derive(Debug)]
pub struct Flush(
    pub(crate) WriteId,
    pub(crate) Sender<Result<WriteId, Fault>>,
);
impl Flush {
    /// Report a cumulative flush. A stopped incarnation drops the notification.
    pub fn durable(self) {
        let _ = self.1.send(Ok(self.0));
    }
    /// Report ambiguous or failed durability. The runtime must stop.
    pub fn failed(self) {
        let _ = self.1.send(Err(Fault));
    }
}

/// An unrecoverable participant failure in this incarnation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault;

/// S1-S4, R4. Reserve room for a complete bounded batch before acquisition.
/// A successful stage must be atomically readable by consensus on return.
/// Physical fencing, prefix recovery and eventual receipts are provider duties.
pub trait Storage<W> {
    /// A permit accepted exactly once by stage. Dropping it returns capacity.
    type Permit;
    /// Return None without blocking when saturated. Prior flushes must still progress.
    fn reserve(&mut self) -> Option<Self::Permit>;
    /// Admission is already reserved. Only fatal failure can interrupt stage.
    fn stage(&mut self, permit: Self::Permit, write: W, receipt: Flush) -> Result<(), Fault>;
}

/// A unique read context, consumed when the quorum barrier resolves.
#[must_use]
#[derive(Debug)]
pub struct Barrier(pub(crate) Sender<Index>);
impl Barrier {
    /// G2. Use only the index established for this request. Drop on cancellation.
    pub fn resolve(self, index: Index) {
        let _ = self.0.send(index);
    }
}

/// R1. The callback can borrow the adapter exclusively until async advancement.
/// Keep RawNode private. Supply all committed positions, including silent no-ops.
#[must_use]
#[allow(missing_debug_implementations)] // Includes an opaque advancement closure.
pub struct Ready<'a, C, W, M> {
    /// Increasing Ready number within this incarnation, starting at one.
    pub id: ReadyId,
    /// Single atomic transaction, absent only for an empty write set.
    pub write: Option<W>,
    /// Raft-classified immediate messages.
    pub immediate: Vec<M>,
    /// Messages requiring cumulative durability.
    pub deferred: Vec<M>,
    /// Contiguous committed positions delivered by Raft. None denotes a no-op.
    pub committed: Vec<(Index, Option<Request<C>>)>,
    /// Return this specific batch once, after synchronous visibility.
    pub advance: Box<dyn FnOnce(Visible) + 'a>,
}

/// Runtime-only permission to advance the outstanding batch.
///
/// ```compile_fail
/// use ikadashi_runtime::Visible;
/// let forged = Visible(());
/// ```
#[derive(Debug)]
pub struct Visible(pub(crate) ());
/// R2. Evidence of an observed durable Ready prefix.
#[derive(Debug)]
pub struct Persisted(pub(crate) ReadyId);
impl Persisted {
    /// Highest covered Ready number.
    pub fn through(self) -> ReadyId {
        self.0
    }
}
/// R3. Evidence of contiguous completed application.
#[derive(Debug)]
pub struct Applied(pub(crate) Index);
impl Applied {
    /// Highest covered log index.
    pub fn through(self) -> Index {
        self.0
    }
}

/// Consensus owns commitment and message classification. This experiment covers
/// asynchronous append, normal entries and no-ops. Reject unsupported work.
/// No method may block waiting for another participant.
pub trait Consensus<C> {
    /// Atomic storage delta.
    type Write;
    /// Peer protocol message.
    type Message;
    /// Submit input. Admission alone cannot establish client success.
    fn propose(&mut self, request: Request<C>);
    /// Resolve only after a valid quorum read barrier.
    fn read_index(&mut self, context: Barrier);
    /// Earliest absolute deadline on the executor's fixed timeline, or None.
    /// Polling must be side-effect free. Recompute after any transition.
    fn poll_timeout(&self) -> Option<crate::Instant>;
    /// Service a due deadline at the observed time. The runtime checks the
    /// current deadline first. Decide how to handle missed logical ticks here.
    /// Consume each elapsed interval at most once and eventually move the
    /// deadline forward or disarm it. Never read a physical clock here.
    fn handle_timeout(&mut self, now: crate::Instant);
    /// Receive a peer message.
    fn receive(&mut self, message: Self::Message);
    /// Return one exclusive batch if available.
    fn ready(&mut self) -> Option<Ready<'_, C, Self::Write, Self::Message>>;
    /// Acknowledge a cumulative prefix and retain newly generated work.
    fn persisted(&mut self, proof: Persisted);
    /// Advance applied progress and retain newly generated work.
    fn applied(&mut self, proof: Applied);
}

/// T1. Hand off without blocking other peers. Ordinary traffic may be lost.
pub trait Transport<M> {
    /// Accept or drop one owned message. Snapshot transfers require separate status.
    fn send(&mut self, message: M);
}
/// P1-P3. Receiving the same immutable event again must be safe.
pub trait Publisher<E> {
    /// Return true only for durable custody of this ID. False leaves it pending.
    /// Downstream must deduplicate atomically with its effect.
    fn offer(&mut self, id: EventId, payload: &E) -> bool;
}

/// T2. Each transfer owns its payload and yields one correlated status.
/// The host tracks the peer and incarnation with the future, reports failures
/// (including cancellation) to consensus and discards obsolete results.
/// Successful transfer does not certify installation or permit local log trim.
/// This extension is separate from the ordinary-message mock driver.
pub trait SnapshotTransport<Peer, Payload> {
    /// Owned operation. Poll fairly and bound concurrent transfers externally.
    type Transfer: core::future::Future<Output = Result<(), Self::Error>>;
    /// Transfer failure, distinct from local storage failure.
    type Error;
    /// Return promptly. The caller controls timeout and retry policy.
    fn send_snapshot(&mut self, peer: Peer, payload: Payload) -> Self::Transfer;
}
