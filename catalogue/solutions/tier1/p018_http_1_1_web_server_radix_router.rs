//! Project 18 — HTTP/1.1 Web Server & Radix Router from Scratch — Reference Solution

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
    let (head, body) = if let Some(pair) = raw.split_once("\r\n\r\n") {
        pair
    } else if let Some(pair) = raw.split_once("\n\n") {
        pair
    } else {
        (raw, "")
    };

    let mut lines = head.lines();
    let req_line = lines
        .next()
        .ok_or_else(|| "empty HTTP request".to_string())?;
    let mut parts = req_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| "missing HTTP method".to_string())?;
    let path = parts
        .next()
        .ok_or_else(|| "missing HTTP path".to_string())?;
    let version = parts
        .next()
        .ok_or_else(|| "missing HTTP version".to_string())?;
    if parts.next().is_some() {
        return Err("unexpected extra token in request line".to_string());
    }

    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (k, v) = line
            .split_once(':')
            .ok_or_else(|| format!("malformed header line: {line}"))?;
        headers.push((k.trim(), v.trim()));
    }

    Ok(HttpRequest {
        method,
        path,
        version,
        headers,
        body,
    })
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

impl<T> Node<T> {
    fn new() -> Self {
        Self {
            static_children: BTreeMap::new(),
            param_child: None,
            wildcard: None,
            handler: None,
        }
    }
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn split_segments(path: &str) -> Vec<&str> {
    let trimmed = path.split('?').next().unwrap_or(path).trim_matches('/');
    if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.split('/').collect()
    }
}

impl<T> Router<T> {
    /// Creates an empty router.
    pub fn new() -> Self {
        Self { root: Node::new() }
    }

    /// Inserts a route pattern such as `"/users/:id/posts"` or `"/files/*path"`.
    pub fn insert(&mut self, pattern: &str, handler: T) {
        let segs = split_segments(pattern);
        let mut node = &mut self.root;
        for seg in segs {
            if let Some(name) = seg.strip_prefix('*') {
                node.wildcard = Some((name.to_string(), handler));
                return;
            } else if let Some(name) = seg.strip_prefix(':') {
                let entry = node
                    .param_child
                    .get_or_insert_with(|| (name.to_string(), Box::new(Node::new())));
                node = entry.1.as_mut();
            } else {
                node = node
                    .static_children
                    .entry(seg.to_string())
                    .or_insert_with(Node::new);
            }
        }
        node.handler = Some(handler);
    }

    /// Matches `path`, returning the handler and extracted route parameters.
    pub fn route(&self, path: &str) -> Option<(&T, BTreeMap<String, String>)> {
        let segs = split_segments(path);
        let mut params = BTreeMap::new();
        Self::match_node(&self.root, &segs, &mut params).map(|h| (h, params))
    }

    fn match_node<'a>(
        node: &'a Node<T>,
        segs: &[&str],
        params: &mut BTreeMap<String, String>,
    ) -> Option<&'a T> {
        if segs.is_empty() {
            return node.handler.as_ref();
        }
        let head = segs[0];
        let tail = &segs[1..];

        if let Some(child) = node.static_children.get(head) {
            if let Some(h) = Self::match_node(child, tail, params) {
                return Some(h);
            }
        }
        if let Some((ref name, ref child)) = node.param_child {
            params.insert(name.clone(), head.to_string());
            if let Some(h) = Self::match_node(child, tail, params) {
                return Some(h);
            }
            params.remove(name);
        }
        if let Some((ref name, ref handler)) = node.wildcard {
            params.insert(name.clone(), segs.join("/"));
            return Some(handler);
        }
        None
    }
}
