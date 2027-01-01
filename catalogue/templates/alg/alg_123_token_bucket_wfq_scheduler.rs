//! Starter for token bucket and WFQ scheduler.

#[derive(Debug, Clone)]
pub struct TokenBucket { pub capacity: f64, pub rate: f64, tokens: f64, last_time: f64 }
impl TokenBucket {
    pub fn new(capacity: f64, rate: f64) -> Self { todo!() }
    pub fn available(&mut self, now: f64) -> f64 { todo!() }
    pub fn allow(&mut self, tokens_needed: f64, now: f64) -> bool { todo!() }
    pub fn tokens(&mut self, now: f64) -> f64 { todo!() }
    pub fn refill_after_idle(&mut self, idle_time: f64) -> f64 { todo!() }
}
#[derive(Debug, Clone)]
pub struct WfqScheduler { weights: Vec<f64>, pub enqueued: u64, pub dequeued: u64 }
impl WfqScheduler {
    pub fn new(weights: &[f64]) -> Self { todo!() }
    pub fn enqueue(&mut self, flow: usize, id: u64, size: u64) -> bool { todo!() }
    pub fn dequeue(&mut self) -> Option<(usize, u64)> { todo!() }
    pub fn total_queued(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn weights(&self) -> &[f64] { todo!() }
    pub fn flow_count(&self) -> usize { todo!() }
}
