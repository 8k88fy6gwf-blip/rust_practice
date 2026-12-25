//! Project 0.20: Mini HTTP Status Checker & Link Validator — Reference Solution.

use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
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

pub fn parse_http_url(url: &str) -> Result<ParsedUrl, String> {
    let rest = url
        .trim()
        .strip_prefix("http://")
        .ok_or_else(|| "URL must start with http://".to_string())?;
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() {
        return Err("missing host".to_string());
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => {
            let port: u16 = p.parse().map_err(|_| format!("invalid port: {p}"))?;
            (h, port)
        }
        None => (authority, 80),
    };
    if host.is_empty() {
        return Err("missing host".to_string());
    }
    Ok(ParsedUrl {
        host: host.to_string(),
        port,
        path: path.to_string(),
    })
}

pub fn build_head_request(url: &ParsedUrl) -> String {
    format!(
        "HEAD {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
        url.path, url.host
    )
}

pub fn parse_status_line(line: &str) -> Result<StatusLine, String> {
    let trimmed = line.trim();
    let mut parts = trimmed.splitn(3, ' ');
    let version = parts.next().ok_or("missing HTTP version")?;
    if !version.starts_with("HTTP/") {
        return Err(format!("invalid HTTP version: {version}"));
    }
    let code_s = parts.next().ok_or("missing status code")?;
    let code: u16 = code_s
        .parse()
        .map_err(|_| format!("invalid status code: {code_s}"))?;
    let reason = parts.next().unwrap_or("").trim().to_string();
    Ok(StatusLine {
        version: version.to_string(),
        code,
        reason,
    })
}

pub fn is_dead_status(code: u16) -> bool {
    code >= 400
}

pub fn check_http_status(url: &ParsedUrl, timeout: Duration) -> io::Result<StatusLine> {
    let addr = format!("{}:{}", url.host, url.port);
    let mut stream = TcpStream::connect(&addr)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    let req = build_head_request(url);
    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let mut first_line = String::new();
    BufReader::new(stream).read_line(&mut first_line)?;
    parse_status_line(&first_line).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
