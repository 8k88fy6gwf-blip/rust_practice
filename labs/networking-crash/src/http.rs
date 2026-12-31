//! Stage 7 — HTTP: HTTP/1.1 message parsing, chunked transfer, and HTTP/2 HPACK.
//!
//! HTTP/1.1 is a text protocol with length-delimited bodies, sometimes chunked.
//! HTTP/2 compresses headers with HPACK, whose integer coding starts with a prefix
//! of N bits in the first byte and continues with base-128 varints.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub target: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Parse an HTTP/1.x request with CRLF line endings. If `Content-Length` is
/// present it must match the body byte count exactly.
pub fn parse_http_request(raw: &[u8]) -> Option<HttpRequest> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&raw[..split]).ok()?;
    let mut lines = head.split("\r\n");
    let request_line = lines.next()?;
    let mut parts = request_line.split(' ');
    let method = parts.next()?.to_string();
    let target = parts.next()?.to_string();
    let version = parts.next()?.to_string();
    if parts.next().is_some() {
        return None;
    }
    if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    if !target.starts_with('/') && target != "*" {
        return None;
    }
    if !version.starts_with("HTTP/1.") {
        return None;
    }
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':')?;
        let name = name.trim();
        if name.is_empty() || name.bytes().any(|b| b.is_ascii_whitespace()) {
            return None;
        }
        headers.push((name.to_string(), value.trim().to_string()));
    }
    let body = raw[split + 4..].to_vec();
    if let Some((_, value)) = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
    {
        let expected: usize = value.parse().ok()?;
        if body.len() != expected {
            return None;
        }
    }
    Some(HttpRequest {
        method,
        target,
        version,
        headers,
        body,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChunkError {
    Truncated,
    BadSize,
    MissingCrlf,
}

fn find_crlf(bytes: &[u8]) -> Option<usize> {
    bytes.windows(2).position(|w| w == b"\r\n")
}

/// Decode an HTTP/1.1 `Transfer-Encoding: chunked` body (including trailers).
pub fn decode_chunked(input: &[u8]) -> Result<Vec<u8>, ChunkError> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let rel = find_crlf(&input[pos..]).ok_or(ChunkError::Truncated)?;
        let line = std::str::from_utf8(&input[pos..pos + rel]).map_err(|_| ChunkError::BadSize)?;
        let size_text = line.split(';').next().unwrap_or("").trim();
        if size_text.is_empty() {
            return Err(ChunkError::BadSize);
        }
        let size = usize::from_str_radix(size_text, 16).map_err(|_| ChunkError::BadSize)?;
        pos += rel + 2;
        if size == 0 {
            // Consume optional trailers until the final blank line.
            loop {
                let rel = find_crlf(&input[pos..]).ok_or(ChunkError::Truncated)?;
                let line = &input[pos..pos + rel];
                pos += rel + 2;
                if line.is_empty() {
                    return Ok(out);
                }
            }
        }
        if pos + size + 2 > input.len() {
            return Err(ChunkError::Truncated);
        }
        out.extend_from_slice(&input[pos..pos + size]);
        if &input[pos + size..pos + size + 2] != b"\r\n" {
            return Err(ChunkError::MissingCrlf);
        }
        pos += size + 2;
    }
}

/// HPACK static table entries required for common request/response headers.
pub fn hpack_static(index: usize) -> Option<(&'static str, &'static str)> {
    match index {
        1 => Some((":authority", "")),
        2 => Some((":method", "GET")),
        3 => Some((":method", "POST")),
        4 => Some((":path", "/")),
        5 => Some((":path", "/index.html")),
        6 => Some((":scheme", "http")),
        7 => Some((":scheme", "https")),
        8 => Some((":status", "200")),
        9 => Some((":status", "204")),
        10 => Some((":status", "206")),
        13 => Some((":status", "400")),
        14 => Some((":status", "404")),
        15 => Some((":status", "500")),
        17 => Some(("accept-encoding", "gzip, deflate")),
        31 => Some(("content-type", "application/json")),
        32 => Some(("cookie", "")),
        33 => Some(("date", "")),
        38 => Some(("host", "")),
        35 => Some(("content-type", "text/html")),
        _ => None,
    }
}

/// HPACK integer encoding with an `prefix_bits`-bit prefix in the first byte.
pub fn hpack_encode_int(value: usize, prefix_bits: u8) -> Vec<u8> {
    assert!((1..=8).contains(&prefix_bits));
    let max_prefix = (1usize << prefix_bits) - 1;
    let mut out = Vec::new();
    if value < max_prefix {
        out.push(value as u8);
        return out;
    }
    out.push(max_prefix as u8);
    let mut rest = value - max_prefix;
    while rest >= 128 {
        out.push(((rest as u8) & 0x7f) | 0x80);
        rest >>= 7;
    }
    out.push(rest as u8);
    out
}

/// Decode an HPACK integer whose prefix occupies the low `prefix_bits` of `bytes[0]`.
pub fn hpack_decode_int(bytes: &[u8], prefix_bits: u8) -> Option<usize> {
    assert!((1..=8).contains(&prefix_bits));
    let first = *bytes.first()?;
    let max_prefix = (1usize << prefix_bits) - 1;
    let mut value = (first as usize) & max_prefix;
    if value < max_prefix {
        return Some(value);
    }
    let mut shift = 0u32;
    let mut idx = 1usize;
    loop {
        let b = *bytes.get(idx)?;
        if shift >= usize::BITS {
            return None;
        }
        let part = ((b & 0x7f) as usize).checked_shl(shift)?;
        value = value.checked_add(part)?;
        if b & 0x80 == 0 {
            return Some(value);
        }
        shift += 7;
        idx += 1;
        if idx > 10 {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_request_with_headers_and_body() {
        let raw = b"POST /api/echo?x=1 HTTP/1.1\r\nHost: example.com\r\nContent-Type: text/plain\r\nContent-Length: 5\r\n\r\nhello";
        let req = parse_http_request(raw).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.target, "/api/echo?x=1");
        assert_eq!(req.version, "HTTP/1.1");
        assert_eq!(req.header("host"), Some("example.com"));
        assert_eq!(req.header("HOST"), Some("example.com"));
        assert_eq!(req.body, b"hello");

        let get = b"GET / HTTP/1.1\r\nHost: a\r\n\r\n";
        let parsed = parse_http_request(get).unwrap();
        assert_eq!(parsed.method, "GET");
        assert!(parsed.body.is_empty());
        assert!(parsed.header("missing").is_none());
    }

    #[test]
    fn rejects_malformed_http_requests() {
        assert!(parse_http_request(b"GET / HTTP/1.1\r\nHost: a\r\n").is_none()); // no terminator
        assert!(parse_http_request(b"GET / HTTP/2.0\r\n\r\n").is_none());
        assert!(parse_http_request(b"get / HTTP/1.1\r\n\r\n").is_none());
        assert!(parse_http_request(b"GET / HTTP/1.1\r\ncontent-length: 10\r\n\r\nshort").is_none());
        assert!(parse_http_request(b"GET / HTTP/1.1\r\nBad Header: x\r\n\r\n").is_none());
    }

    #[test]
    fn decodes_chunked_bodies_and_errors() {
        let body = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert_eq!(decode_chunked(body).unwrap(), b"hello world");

        let upper = b"A\r\n0123456789\r\n0\r\nX-Trailer: yes\r\n\r\n";
        assert_eq!(decode_chunked(upper).unwrap(), b"0123456789");

        assert_eq!(decode_chunked(b"zz\r\n"), Err(ChunkError::BadSize));
        assert_eq!(decode_chunked(b"5\r\nhel"), Err(ChunkError::Truncated));
        assert_eq!(decode_chunked(b"5\r\nhelloXX"), Err(ChunkError::MissingCrlf));
        assert_eq!(decode_chunked(b""), Err(ChunkError::Truncated));
    }

    #[test]
    fn hpack_static_table_lookup() {
        assert_eq!(hpack_static(2), Some((":method", "GET")));
        assert_eq!(hpack_static(3), Some((":method", "POST")));
        assert_eq!(hpack_static(4), Some((":path", "/")));
        assert_eq!(hpack_static(8), Some((":status", "200")));
        assert_eq!(hpack_static(17), Some(("accept-encoding", "gzip, deflate")));
        assert_eq!(hpack_static(0), None);
        assert_eq!(hpack_static(999), None);
    }

    #[test]
    fn hpack_integer_round_trip_with_prefixes() {
        for prefix in 1..=8u8 {
            let max_prefix = (1usize << prefix) - 1;
            for value in [0usize, 1, 10, max_prefix.saturating_sub(1), max_prefix, max_prefix + 1, 1337] {
                let encoded = hpack_encode_int(value, prefix);
                assert_eq!(hpack_decode_int(&encoded, prefix), Some(value), "prefix {prefix} value {value}");
            }
        }
        assert_eq!(hpack_encode_int(10, 7), vec![10]);
        assert_eq!(hpack_encode_int(1337, 5), vec![0x1f, 0x9a, 0x0a]);
        assert_eq!(hpack_decode_int(&[0x82], 7), Some(2)); // high flag bit ignored
        assert_eq!(hpack_decode_int(&[], 5), None);
        assert_eq!(hpack_decode_int(&[0x1f], 5), None); // continuation missing
    }
}
