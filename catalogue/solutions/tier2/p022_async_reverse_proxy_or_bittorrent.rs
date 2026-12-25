//! Project 22: Async Reverse Proxy or BitTorrent Client

#[derive(Debug, Clone)]
pub struct TokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last_refill: f64,
}

impl TokenBucket {
    pub fn new(capacity: f64, refill_per_sec: f64, now_secs: f64) -> Self {
        Self {
            capacity,
            refill_per_sec,
            tokens: capacity,
            last_refill: now_secs,
        }
    }

    fn refill(&mut self, now_secs: f64) {
        if now_secs > self.last_refill {
            let elapsed = now_secs - self.last_refill;
            self.tokens = (self.tokens + elapsed * self.refill_per_sec).min(self.capacity);
            self.last_refill = now_secs;
        }
    }

    pub fn available(&mut self, now_secs: f64) -> f64 {
        self.refill(now_secs);
        self.tokens
    }

    pub fn try_acquire(&mut self, cost: f64, now_secs: f64) -> bool {
        self.refill(now_secs);
        if self.tokens + 1e-12 >= cost {
            self.tokens = (self.tokens - cost).max(0.0);
            true
        } else {
            false
        }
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
        Self::default()
    }

    pub fn add_route(
        &mut self,
        prefix: impl Into<String>,
        strip_prefix: bool,
        backends: Vec<Backend>,
    ) {
        self.routes.push(Route {
            prefix: prefix.into(),
            strip_prefix,
            backends,
            next_idx: 0,
        });
    }

    pub fn select_backend(&mut self, path: &str) -> Option<(String, String)> {
        let route_idx = self
            .routes
            .iter()
            .enumerate()
            .filter(|(_, r)| path.starts_with(&r.prefix))
            .max_by_key(|(_, r)| r.prefix.len())
            .map(|(i, _)| i)?;

        let route = &mut self.routes[route_idx];
        let n = route.backends.len();
        if n == 0 {
            return None;
        }
        let mut chosen = None;
        for offset in 0..n {
            let idx = (route.next_idx + offset) % n;
            if route.backends[idx].healthy {
                route.next_idx = (idx + 1) % n;
                chosen = Some(route.backends[idx].addr.clone());
                break;
            }
        }
        let addr = chosen?;
        let rewritten = if route.strip_prefix {
            let rest = &path[route.prefix.len()..];
            if rest.is_empty() {
                "/".to_string()
            } else if rest.starts_with('/') {
                rest.to_string()
            } else {
                format!("/{rest}")
            }
        } else {
            path.to_string()
        };
        Some((addr, rewritten))
    }

    pub fn set_health(&mut self, backend_id: &str, healthy: bool) -> usize {
        let mut updated = 0;
        for route in &mut self.routes {
            for b in &mut route.backends {
                if b.id == backend_id {
                    b.healthy = healthy;
                    updated += 1;
                }
            }
        }
        updated
    }
}
