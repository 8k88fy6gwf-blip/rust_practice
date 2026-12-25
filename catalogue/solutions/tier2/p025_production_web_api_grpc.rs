//! Project 25: Production Web API & gRPC Microservice Gateway

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteMatch {
    pub handler_id: String,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone)]
struct RouteEntry {
    method: Method,
    segments: Vec<String>,
    handler_id: String,
}

fn split_path(path: &str) -> Vec<&str> {
    let clean = path.split('?').next().unwrap_or(path);
    clean.trim_matches('/').split('/').filter(|s| !s.is_empty()).collect()
}

#[derive(Debug, Default)]
pub struct Router {
    routes: Vec<RouteEntry>,
}

impl Router {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, method: Method, pattern: &str, handler_id: impl Into<String>) {
        let segments = split_path(pattern).into_iter().map(str::to_string).collect();
        self.routes.push(RouteEntry {
            method,
            segments,
            handler_id: handler_id.into(),
        });
    }

    pub fn match_route(&self, method: Method, path: &str) -> Option<RouteMatch> {
        let incoming = split_path(path);
        for entry in &self.routes {
            if entry.method != method {
                continue;
            }
            let mut params = HashMap::new();
            let mut matched = true;
            let mut i = 0;
            while i < entry.segments.len() {
                let pat = &entry.segments[i];
                if let Some(name) = pat.strip_prefix('*') {
                    let tail = if i < incoming.len() {
                        incoming[i..].join("/")
                    } else {
                        String::new()
                    };
                    params.insert(name.to_string(), tail);
                    i = incoming.len();
                    break;
                }
                if i >= incoming.len() {
                    matched = false;
                    break;
                }
                if let Some(name) = pat.strip_prefix(':') {
                    params.insert(name.to_string(), incoming[i].to_string());
                } else if pat != incoming[i] {
                    matched = false;
                    break;
                }
                i += 1;
            }
            if matched && i == incoming.len() {
                return Some(RouteMatch {
                    handler_id: entry.handler_id.clone(),
                    params,
                });
            }
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
    pub trace_id: Option<String>,
}

pub fn dispatch(router: &Router, req: &Request, required_token: Option<&str>) -> Response {
    let trace_id = req.headers.get("x-trace-id").cloned();
    if let Some(expected) = required_token {
        let auth = req.headers.get("authorization").map(String::as_str);
        if auth != Some(expected) {
            return Response {
                status: 401,
                body: "unauthorized".into(),
                trace_id,
            };
        }
    }
    match router.match_route(req.method, &req.path) {
        Some(m) => Response {
            status: 200,
            body: m.handler_id,
            trace_id,
        },
        None => Response {
            status: 404,
            body: "not found".into(),
            trace_id,
        },
    }
}
