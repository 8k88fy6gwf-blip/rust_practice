//! Project 22: Async Reverse Proxy or BitTorrent Client
//!
//! Implement a token-bucket rate limiter and a prefix-matching reverse proxy
//! router with round-robin selection over healthy backends.

#[derive(Debug, Clone)]
pub struct TokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last_refill: f64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64, now_secs: f64) -> Self {
        todo!()
    }

    pub fn available(&mut self, now_secs: f64) -> f64 {
        todo!()
    }

    /// Consume `cost` tokens if available at `now_secs`; returns `true` if allowed.
    pub fn try_acquire(&mut self, cost: f64, now_secs: f64) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backend {
    pub id: String,
    pub addr: String,
    pub healthy: bool,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub prefix: String,
    pub strip_prefix: bool,
    pub backends: Vec<Backend>,
    next_idx: usize,
}

#[derive(Debug, Default)]
pub struct ProxyRouter {
    routes: Vec<Route>,
}

impl ProxyRouter {
    pub fn new() -> Self {
        todo!()
    }

    pub fn add_route(&mut self, prefix: impl Into<String>, strip_prefix: bool, backends: Vec<Backend>) {
        todo!()
    }

    /// Match the longest prefix route for `path`, rewrite the path if `strip_prefix` is set,
    /// and return `(backend_addr, rewritten_path)` from the next healthy backend (round-robin).
    pub fn select_backend(&mut self, path: &str) -> Option<(String, String)> {
        todo!()
    }

    /// Update health status of all backends matching `backend_id`. Returns count updated.
    pub fn set_health(&mut self, backend_id: &str, healthy: bool) -> usize {
        todo!()
    }
}
