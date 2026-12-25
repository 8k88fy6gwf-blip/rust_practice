//! Project 0.20: Mini HTTP Status Checker & Link Validator.
//!
//! Parse `http://` URLs, build minimal HTTP/1.0 `HEAD` requests, parse status
//! lines, classify dead links, and perform raw `std::net::TcpStream` checks
//! with timeouts.

use std::io;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    pub host: String,
    pub port: u16,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLine {
    pub version: String,
    pub code: u16,
    pub reason: String,
}

/// Parse an `http://host[:port][/path]` URL into components (default port 80, path `/`).
pub fn parse_http_url(url: &str) -> Result<ParsedUrl, String> {
    let _ = url;
    todo!()
}

/// Format a minimal HTTP/1.0 `HEAD` request string.
pub fn build_head_request(url: &ParsedUrl) -> String {
    let _ = url;
    todo!()
}

/// Parse an HTTP status line such as `"HTTP/1.1 404 Not Found"`.
pub fn parse_status_line(line: &str) -> Result<StatusLine, String> {
    let _ = line;
    todo!()
}

/// Return true if an HTTP status code represents a dead/error response (4xx or 5xx).
pub fn is_dead_status(code: u16) -> bool {
    let _ = code;
    todo!()
}

/// Connect over TCP with `timeout`, send a `HEAD` request, and parse the response status line.
pub fn check_http_status(url: &ParsedUrl, timeout: Duration) -> io::Result<StatusLine> {
    let _ = (url, timeout);
    todo!()
}
