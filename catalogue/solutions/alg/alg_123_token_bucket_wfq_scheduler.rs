//! Token-bucket traffic policing and weighted fair queueing (finish-tag) scheduler.

use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct TokenBucket { pub capacity: f64, pub rate: f64, tokens: f64, last_time: f64 }

impl TokenBucket {
    pub fn new(capacity: f64, rate: f64) -> Self {
        assert!(capacity > 0.0 && rate > 0.0);
        Self { capacity, rate, tokens: capacity, last_time: 0.0 }
    }
    pub fn available(&mut self, now: f64) -> f64 {
        let dt = (now - self.last_time).max(0.0);
        self.tokens = (self.tokens + dt * self.rate).min(self.capacity);
        self.last_time = self.last_time.max(now);
        self.tokens
    }
    pub fn allow(&mut self, tokens_needed: f64, now: f64) -> bool {
        let avail = self.available(now);
        if tokens_needed <= avail {
            self.tokens -= tokens_needed;
            true
        } else { false }
    }
    pub fn tokens(&mut self, now: f64) -> f64 { self.available(now) }
    pub fn refill_after_idle(&mut self, idle_time: f64) -> f64 {
        self.available(self.last_time + idle_time)
    }
}

#[derive(Debug, Clone)]
struct QueuedPacket { id: u64, size: u64, finish: f64 }

#[derive(Debug, Clone)]
pub struct WfqScheduler {
    weights: Vec<f64>,
    queues: Vec<VecDeque<QueuedPacket>>,
    flow_finish: Vec<f64>,
    virtual_time: f64,
    pub enqueued: u64,
    pub dequeued: u64,
}

impl WfqScheduler {
    pub fn new(weights: &[f64]) -> Self {
        assert!(!weights.is_empty() && weights.iter().all(|&w| w > 0.0));
        Self { weights: weights.to_vec(), queues: vec![VecDeque::new(); weights.len()],
               flow_finish: vec![0.0; weights.len()], virtual_time: 0.0, enqueued: 0, dequeued: 0 }
    }
    pub fn enqueue(&mut self, flow: usize, id: u64, size: u64) -> bool {
        if flow >= self.weights.len() || size == 0 { return false; }
        let start = self.flow_finish[flow].max(self.virtual_time);
        let finish = start + size as f64 / self.weights[flow];
        self.flow_finish[flow] = finish;
        self.queues[flow].push_back(QueuedPacket { id, size, finish });
        self.enqueued += 1;
        true
    }
    pub fn dequeue(&mut self) -> Option<(usize, u64)> {
        let mut best: Option<(usize, f64)> = None;
        for (flow, q) in self.queues.iter().enumerate() {
            if let Some(p) = q.front() {
                if best.map_or(true, |(_, f)| p.finish < f) { best = Some((flow, p.finish)); }
            }
        }
        let (flow, finish) = best?;
        let packet = self.queues[flow].pop_front().unwrap();
        self.virtual_time = finish;
        self.dequeued += 1;
        Some((flow, packet.id))
    }
    pub fn total_queued(&self) -> usize { self.queues.iter().map(|q| q.len()).sum() }
    pub fn is_empty(&self) -> bool { self.total_queued() == 0 }
    pub fn weights(&self) -> &[f64] { &self.weights }
    pub fn flow_count(&self) -> usize { self.weights.len() }
}
