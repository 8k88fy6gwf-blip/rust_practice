//! Project 25: Production Web API & gRPC Microservice Gateway
//!
//! Implement a typed HTTP route parameter matcher supporting static segments,
//! `:param` captures, and `*wildcard` tails, plus simple auth/trace dispatch.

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

#[derive(Debug, Default)]
pub struct Router {
    routes: Vec<RouteEntry>,
}

impl Router {
    pub fn new() -> Self {
        todo!()
    }

    /// Register a route pattern such as `/users/:id/posts` or `/files/*path`.
    pub fn add(&mut self, method: Method, pattern: &str, handler_id: impl Into<String>) {
        todo!()
    }

    /// Match an incoming HTTP method and path, extracting `:param` and `*wildcard` values.
    pub fn match_route(&self, method: Method, path: &str) -> Option<RouteMatch> {
        todo!()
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

/// Dispatch a request through `router`, enforcing an optional bearer token
/// and propagating the `x-trace-id` header onto the response.
pub fn dispatch(router: &Router, req: &Request, required_token: Option<&str>) -> Response {
    todo!()
}
