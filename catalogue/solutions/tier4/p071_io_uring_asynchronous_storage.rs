//! Project 71: io_uring Asynchronous Storage & Network Server
//!
//! Safe completion-based SQ/CQ ring tracker modeling Linux `io_uring` buffer
//! ownership invariants so in-flight buffers cannot be reused until reaped.

use std::collections::{HashMap, VecDeque};

pub const ECANCELED: i32 = -125;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Nop,
    Read { buf_id: usize, offset: u64, len: usize },
    Write { buf_id: usize, offset: u64, len: usize },
}

impl Op {
    fn buf_id(self) -> Option<usize> {
        match self {
            Op::Nop => None,
            Op::Read { buf_id, .. } | Op::Write { buf_id, .. } => Some(buf_id),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cqe {
    pub user_data: u64,
    pub result: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufState {
    UserOwned,
    InFlight(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RingError {
    SqFull,
    InvalidBuffer(usize),
    BufferInFlight(usize),
    UnknownSubmission(u64),
}

struct Sqe {
    user_data: u64,
    op: Op,
}

/// Models an io_uring submission queue, completion queue, and registered buffer pool.
pub struct IoRing {
    sq_capacity: usize,
    next_user_data: u64,
    sq: VecDeque<Sqe>,
    cq: VecDeque<Cqe>,
    buffers: Vec<BufState>,
    cqe_bufs: HashMap<u64, usize>,
}

impl IoRing {
    pub fn new(sq_capacity: usize, num_buffers: usize) -> Self {
        Self {
            sq_capacity,
            next_user_data: 1,
            sq: VecDeque::new(),
            cq: VecDeque::new(),
            buffers: vec![BufState::UserOwned; num_buffers],
            cqe_bufs: HashMap::new(),
        }
    }

    /// Submits an operation to the SQ, transferring any referenced buffer to kernel ownership.
    pub fn submit(&mut self, op: Op) -> Result<u64, RingError> {
        if self.sq.len() >= self.sq_capacity {
            return Err(RingError::SqFull);
        }
        if let Some(buf_id) = op.buf_id() {
            let state = self.buffers.get(buf_id).ok_or(RingError::InvalidBuffer(buf_id))?;
            if *state != BufState::UserOwned {
                return Err(RingError::BufferInFlight(buf_id));
            }
        }
        let user_data = self.next_user_data;
        self.next_user_data += 1;
        if let Some(buf_id) = op.buf_id() {
            self.buffers[buf_id] = BufState::InFlight(user_data);
        }
        self.sq.push_back(Sqe { user_data, op });
        Ok(user_data)
    }

    /// Simulates the kernel completing the oldest queued SQE and posting a CQE.
    pub fn complete_next(&mut self, result: i32) -> Option<Cqe> {
        let sqe = self.sq.pop_front()?;
        if let Some(buf_id) = sqe.op.buf_id() {
            self.cqe_bufs.insert(sqe.user_data, buf_id);
        }
        let cqe = Cqe {
            user_data: sqe.user_data,
            result,
        };
        self.cq.push_back(cqe);
        Some(cqe)
    }

    /// Reaps the next CQE from the CQ, returning any associated buffer to `UserOwned`.
    pub fn reap_cqe(&mut self) -> Option<Cqe> {
        let cqe = self.cq.pop_front()?;
        if let Some(buf_id) = self.cqe_bufs.remove(&cqe.user_data) {
            self.buffers[buf_id] = BufState::UserOwned;
        }
        Some(cqe)
    }

    /// Requests cancellation of an in-flight submission, posting `-ECANCELED` to CQ.
    pub fn cancel(&mut self, user_data: u64) -> Result<(), RingError> {
        let pos = self
            .sq
            .iter()
            .position(|s| s.user_data == user_data)
            .ok_or(RingError::UnknownSubmission(user_data))?;
        let sqe = self.sq.remove(pos).unwrap();
        if let Some(buf_id) = sqe.op.buf_id() {
            self.cqe_bufs.insert(sqe.user_data, buf_id);
        }
        self.cq.push_back(Cqe {
            user_data: sqe.user_data,
            result: ECANCELED,
        });
        Ok(())
    }

    pub fn buf_state(&self, buf_id: usize) -> Result<BufState, RingError> {
        self.buffers
            .get(buf_id)
            .copied()
            .ok_or(RingError::InvalidBuffer(buf_id))
    }

    pub fn sq_len(&self) -> usize {
        self.sq.len()
    }

    pub fn cq_len(&self) -> usize {
        self.cq.len()
    }
}
