//! Project 18 — HTTP/1.1 Web Server & Radix Router from Scratch
//!
//! Zero-copy HTTP/1.1 request parser and parameterized path router supporting
//! static segments, `:param` captures, and `*wildcard` catch-alls.

use std::collections::BTreeMap;

/// Zero-copy parsed HTTP/1.1 request borrowing directly from raw request text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub version: &'a str,
    pub headers: Vec<(&'a str, &'a str)>,
    pub body: &'a str,
}

/// Parses a raw HTTP/1.1 request (supports both `\r\n` and `\n` line endings).
pub fn parse_http_request<'a>(raw: &'a str) -> Result<HttpRequest<'a>, String> {
    todo!("split head/body, parse request line and header key: value pairs")
}

/// Parameterized path router storing handlers of type `T`.
pub struct Router<T> {
    root: Node<T>,
}

struct Node<T> {
    static_children: BTreeMap<String, Node<T>>,
    param_child: Option<(String, Box<Node<T>>)>,
    wildcard: Option<(String, T)>,
    handler: Option<T>,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Router<T> {
    /// Creates an empty router.
    pub fn new() -> Self {
        todo!("initialize root Node")
    }

    /// Inserts a route pattern such as `"/users/:id/posts"` or `"/files/*path"`.
    pub fn insert(&mut self, pattern: &str, handler: T) {
        todo!("walk path segments creating static, :param, or *wildcard nodes")
    }

    /// Matches `path`, returning the handler and extracted route parameters.
    /// Static segments take precedence over `:param`, which takes precedence over `*wildcard`.
    pub fn route(&self, path: &str) -> Option<(&T, BTreeMap<String, String>)> {
        todo!("traverse trie preferring static -> param -> wildcard")
    }
}
