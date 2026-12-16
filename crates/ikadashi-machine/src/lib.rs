//! ME-1 decisions without I/O. The simulator and future runtime supply observations.
//! This is an internal workspace boundary.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::VecDeque;

/// Raft Ready number within one RawNode lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadyId(pub u64);

/// Logical storage transaction within the same incarnation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WriteId(pub u64);

/// ME-1 R2. A write and all following empty batches share a durability dependency.
#[derive(Debug, Default)]
pub struct ReadyPrefix {
    pending: VecDeque<(WriteId, ReadyId)>,
    eligible: Option<ReadyId>,
}

impl ReadyPrefix {
    /// Record a released Ready in order, after synchronous storage visibility.
    /// Supply its final staged write, or None when no write was required.
    /// The caller supplies increasing IDs and reports releases before their receipts.
    pub fn release(&mut self, ready: ReadyId, write: Option<WriteId>) {
        if let Some(write) = write {
            self.pending.push_back((write, ready));
        } else if let Some((_, through)) = self.pending.back_mut() {
            *through = ready;
        } else {
            self.eligible = Some(ready);
        }
    }

    /// Observe a truthful cumulative durability receipt from this incarnation.
    pub fn observe(&mut self, durable: WriteId) {
        while let Some(&(write, through)) = self.pending.front() {
            if write > durable {
                break;
            }
            self.pending.pop_front();
            self.eligible = Some(through);
        }
    }

    /// Highest Ready safe for persistence acknowledgement and deferred sends.
    /// The caller tracks which effects it has already performed.
    pub fn eligible(&self) -> Option<ReadyId> {
        self.eligible
    }
}

mod coordination;
pub use coordination::{Command, Coordinator, Image, Outcome};
