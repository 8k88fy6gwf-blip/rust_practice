//! Minimal async key-value HTTP service built on Tokio (no web framework).
//!
//! Endpoints:
//!   GET  /health            -> "ok"
//!   GET  /keys              -> sorted keys, one per line
//!   GET  /kv/{key}          -> value (200) or 404
//!   PUT  /kv/{key}          -> store request body, returns "stored"
//!   DELETE /kv/{key}        -> remove key, returns "deleted" or 404

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, RwLock};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

#[derive(Clone, Default)]
pub struct KvStore {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.inner
            .read()
            .expect("store lock poisoned")
            .get(key)
            .cloned()
    }

    pub fn set(&self, key: impl Into<String>, value: impl Into<String>) {
        self.inner
            .write()
            .expect("store lock poisoned")
            .insert(key.into(), value.into());
    }

    pub fn delete(&self, key: &str) -> bool {
        self.inner
            .write()
            .expect("store lock poisoned")
            .remove(key)
            .is_some()
    }

    pub fn keys_sorted(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .inner
            .read()
            .expect("store lock poisoned")
            .keys()
            .cloned()
            .collect();
        keys.sort();
        keys
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub body: String,
}

fn find_header_end(data: &[u8]) -> Option<usize> {
    data.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Parse the HTTP method, path, and body (Content-Length delimited).
pub fn parse_request(raw: &[u8]) -> Result<Request, &'static str> {
    let header_end = find_header_end(raw).ok_or("incomplete headers")?;
    let header_text = std::str::from_utf8(&raw[..header_end]).map_err(|_| "invalid utf8")?;
    let mut lines = header_text.lines();
    let first = lines.next().ok_or("empty request")?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("missing method")?;
    let path = parts.next().ok_or("missing path")?;
    let content_length = lines
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            if k.trim().eq_ignore_ascii_case("content-length") {
                v.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    let body_start = header_end + 4;
    let body_end = (body_start + content_length).min(raw.len());
    let body = String::from_utf8_lossy(&raw[body_start..body_end]).to_string();
    Ok(Request {
        method: method.to_string(),
        path: path.to_string(),
        body,
    })
}

fn response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn route(store: &KvStore, req: &Request) -> String {
    if req.path == "/health" {
        return response("200 OK", "ok\n");
    }
    if req.path == "/keys" && req.method == "GET" {
        let mut body = store.keys_sorted().join("\n");
        if !body.is_empty() {
            body.push('\n');
        }
        return response("200 OK", &body);
    }
    if let Some(key) = req.path.strip_prefix("/kv/") {
        if key.is_empty() {
            return response("400 Bad Request", "empty key\n");
        }
        match req.method.as_str() {
            "GET" => match store.get(key) {
                Some(v) => response("200 OK", &format!("{v}\n")),
                None => response("404 Not Found", "not found\n"),
            },
            "PUT" | "POST" => {
                store.set(key, req.body.clone());
                response("200 OK", "stored\n")
            }
            "DELETE" => {
                if store.delete(key) {
                    response("200 OK", "deleted\n")
                } else {
                    response("404 Not Found", "not found\n")
                }
            }
            _ => response("405 Method Not Allowed", "method not allowed\n"),
        }
    } else {
        response("404 Not Found", "not found\n")
    }
}

async fn read_http_request(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut data = Vec::with_capacity(1024);
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        if let Some(header_end) = find_header_end(&data) {
            // Determine Content-Length to know when the body is complete.
            let header_text = String::from_utf8_lossy(&data[..header_end]);
            let mut content_length = 0usize;
            for line in header_text.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        content_length = v.trim().parse().unwrap_or(0);
                    }
                }
            }
            if data.len() >= header_end + 4 + content_length {
                break;
            }
        }
    }
    Ok(data)
}

/// Handle one HTTP connection (connection: close).
pub async fn handle_connection(mut stream: TcpStream, store: KvStore) -> io::Result<()> {
    let raw = read_http_request(&mut stream).await?;
    let reply = match parse_request(&raw) {
        Ok(req) => route(&store, &req),
        Err(msg) => response("400 Bad Request", &format!("{msg}\n")),
    };
    stream.write_all(reply.as_bytes()).await?;
    stream.shutdown().await?;
    Ok(())
}

/// Serve until `shutdown` watch becomes `true`.
pub async fn serve(
    listener: TcpListener,
    store: KvStore,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<()> {
    loop {
        tokio::select! {
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                let (stream, _peer) = accepted?;
                let store = store.clone();
                tokio::spawn(async move {
                    if let Err(e) = handle_connection(stream, store).await {
                        eprintln!("connection error: {e}");
                    }
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    async fn send(addr: std::net::SocketAddr, raw: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(raw.as_bytes()).await.unwrap();
        let mut out = String::new();
        stream.read_to_string(&mut out).await.unwrap();
        out
    }

    #[test]
    fn parse_put_request() {
        let raw = b"PUT /kv/hello HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nworld";
        let req = parse_request(raw).unwrap();
        assert_eq!(req.method, "PUT");
        assert_eq!(req.path, "/kv/hello");
        assert_eq!(req.body, "world");
    }

    #[test]
    fn parse_missing_body_uses_zero_length() {
        let raw = b"GET /health HTTP/1.1\r\nHost: x\r\n\r\n";
        let req = parse_request(&raw[..]).unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/health");
        assert_eq!(req.body, "");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn end_to_end_http_requests() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let store = KvStore::new();
        let (tx, rx) = watch::channel(false);
        let server = tokio::spawn(serve(listener, store, rx));

        let health = send(addr, "GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
        assert!(health.starts_with("HTTP/1.1 200 OK"));
        assert!(health.ends_with("\r\n\r\nok\n"));

        let put = send(
            addr,
            "PUT /kv/greeting HTTP/1.1\r\nHost: localhost\r\nContent-Length: 5\r\n\r\nhello",
        )
        .await;
        assert!(put.ends_with("\r\n\r\nstored\n"));

        let get = send(addr, "GET /kv/greeting HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
        assert!(get.ends_with("\r\n\r\nhello\n"));

        let keys = send(addr, "GET /keys HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
        assert!(keys.ends_with("\r\n\r\ngreeting\n"));

        let del = send(
            addr,
            "DELETE /kv/greeting HTTP/1.1\r\nHost: localhost\r\n\r\n",
        )
        .await;
        assert!(del.ends_with("\r\n\r\ndeleted\n"));

        let missing = send(addr, "GET /kv/greeting HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
        assert!(missing.starts_with("HTTP/1.1 404 Not Found"));

        tx.send(true).unwrap();
        server.await.unwrap().unwrap();
    }
}
