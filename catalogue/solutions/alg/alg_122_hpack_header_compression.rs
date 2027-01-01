//! HPACK header compression: prefix integers, static table, dynamic table
//! insertion/eviction and raw (non-Huffman) string literals.

use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderField { pub name: String, pub value: String }
impl HeaderField {
    pub fn new(name: &str, value: &str) -> Self { Self { name: name.into(), value: value.into() } }
    fn size(&self) -> usize { self.name.len() + self.value.len() + 32 }
}

pub const STATIC_TABLE: &[(&str, &str)] = &[
    (":authority", ""), (":method", "GET"), (":method", "POST"), (":path", "/"),
    (":path", "/index.html"), (":scheme", "http"), (":scheme", "https"),
    (":status", "200"), (":status", "204"), (":status", "206"), (":status", "304"),
    (":status", "400"), (":status", "404"), (":status", "500"), ("accept-charset", ""),
    ("accept-encoding", "gzip, deflate"), ("accept-language", ""), ("accept-ranges", ""),
    ("accept", ""), ("access-control-allow-origin", ""), ("age", ""), ("allow", ""),
    ("authorization", ""), ("cache-control", ""), ("content-disposition", ""),
    ("content-encoding", ""), ("content-language", ""), ("content-length", ""),
    ("content-location", ""), ("content-range", ""), ("content-type", ""), ("cookie", ""),
    ("date", ""), ("etag", ""), ("expect", ""), ("expires", ""), ("from", ""), ("host", ""),
    ("if-match", ""), ("if-modified-since", ""), ("if-none-match", ""), ("if-range", ""),
    ("if-unmodified-since", ""), ("last-modified", ""), ("link", ""), ("location", ""),
    ("max-forwards", ""), ("proxy-authenticate", ""), ("proxy-authorization", ""),
    ("range", ""), ("referer", ""), ("refresh", ""), ("retry-after", ""), ("server", ""),
    ("set-cookie", ""), ("strict-transport-security", ""), ("transfer-encoding", ""),
    ("user-agent", ""), ("vary", ""), ("via", ""), ("www-authenticate", ""),
];

pub fn encode_int(out: &mut Vec<u8>, prefix_bits: u8, prefix_val: u8, mut value: usize) {
    let max = (1usize << prefix_bits) - 1;
    if value < max {
        out.push(prefix_val | value as u8);
        return;
    }
    out.push(prefix_val | max as u8);
    value -= max;
    while value >= 128 {
        out.push(((value % 128) + 128) as u8);
        value /= 128;
    }
    out.push(value as u8);
}

pub fn decode_int(data: &[u8], pos: &mut usize, prefix_bits: u8) -> Result<usize, String> {
    if *pos >= data.len() { return Err("truncated integer".into()); }
    let max = (1usize << prefix_bits) - 1;
    let mut value = (data[*pos] as usize) & max;
    *pos += 1;
    if value < max { return Ok(value); }
    let mut shift = 0;
    loop {
        if *pos >= data.len() { return Err("truncated integer continuation".into()); }
        let b = data[*pos];
        *pos += 1;
        value = value.checked_add(((b & 0x7f) as usize) << shift).ok_or("integer overflow")?;
        if b & 0x80 == 0 { break; }
        shift += 7;
        if shift > 28 { return Err("integer too long".into()); }
    }
    Ok(value)
}

fn encode_str(out: &mut Vec<u8>, s: &str) {
    encode_int(out, 7, 0, s.len());
    out.extend_from_slice(s.as_bytes());
}
fn decode_str(data: &[u8], pos: &mut usize) -> Result<String, String> {
    if *pos >= data.len() { return Err("truncated string".into()); }
    if data[*pos] & 0x80 != 0 { return Err("Huffman-coded strings are not supported".into()); }
    let len = decode_int(data, pos, 7)?;
    if *pos + len > data.len() { return Err("truncated string bytes".into()); }
    let s = std::str::from_utf8(&data[*pos..*pos + len]).map_err(|_| "invalid UTF-8")?.to_string();
    *pos += len;
    Ok(s)
}

#[derive(Debug, Clone)]
pub struct HpackContext { pub dynamic: VecDeque<HeaderField>, pub max_size: usize, pub current_size: usize }

impl HpackContext {
    pub fn new(max_size: usize) -> Self { Self { dynamic: VecDeque::new(), max_size, current_size: 0 } }
    pub fn lookup(&self, index: usize) -> Option<HeaderField> {
        if index == 0 { return None; }
        if index <= STATIC_TABLE.len() {
            let (n, v) = STATIC_TABLE[index - 1];
            Some(HeaderField::new(n, v))
        } else {
            self.dynamic.get(index - STATIC_TABLE.len() - 1).cloned()
        }
    }
    fn insert_dynamic(&mut self, field: HeaderField) {
        let size = field.size();
        if size > self.max_size { self.dynamic.clear(); self.current_size = 0; return; }
        while self.current_size + size > self.max_size {
            if let Some(old) = self.dynamic.pop_back() { self.current_size -= old.size(); }
        }
        self.dynamic.push_front(field);
        self.current_size += size;
    }
    fn find_index(&self, field: &HeaderField) -> Option<usize> {
        for (i, &(n, v)) in STATIC_TABLE.iter().enumerate() {
            if n == field.name && v == field.value { return Some(i + 1); }
        }
        for (i, f) in self.dynamic.iter().enumerate() {
            if f == field { return Some(STATIC_TABLE.len() + 1 + i); }
        }
        None
    }
    fn find_name_index(&self, name: &str) -> Option<usize> {
        for (i, &(n, _)) in STATIC_TABLE.iter().enumerate() { if n == name { return Some(i + 1); } }
        for (i, f) in self.dynamic.iter().enumerate() {
            if f.name == name { return Some(STATIC_TABLE.len() + 1 + i); }
        }
        None
    }
    pub fn encode_headers(&mut self, headers: &[HeaderField]) -> Vec<u8> {
        let mut out = Vec::new();
        for header in headers {
            if let Some(idx) = self.find_index(header) {
                encode_int(&mut out, 7, 0x80, idx);
            } else if let Some(name_idx) = self.find_name_index(&header.name) {
                encode_int(&mut out, 6, 0x40, name_idx);
                encode_str(&mut out, &header.value);
                self.insert_dynamic(header.clone());
            } else {
                encode_int(&mut out, 6, 0x40, 0);
                encode_str(&mut out, &header.name);
                encode_str(&mut out, &header.value);
                self.insert_dynamic(header.clone());
            }
        }
        out
    }
}

pub fn decode_headers(data: &[u8], max_size: usize) -> Result<Vec<HeaderField>, String> {
    let mut ctx = HpackContext::new(max_size);
    let mut pos = 0usize;
    let mut out = Vec::new();
    while pos < data.len() {
        let b = data[pos];
        if b & 0x80 != 0 {
            let idx = decode_int(data, &mut pos, 7)?;
            let field = ctx.lookup(idx).ok_or_else(|| format!("invalid indexed header {idx}"))?;
            out.push(field);
        } else if b & 0xc0 == 0x40 {
            let idx = decode_int(data, &mut pos, 6)?;
            let name = if idx == 0 { decode_str(data, &mut pos)? } else {
                ctx.lookup(idx).ok_or_else(|| format!("invalid name index {idx}"))?.name
            };
            let value = decode_str(data, &mut pos)?;
            let field = HeaderField { name, value };
            ctx.insert_dynamic(field.clone());
            out.push(field);
        } else if b & 0xe0 == 0x20 {
            let new_size = decode_int(data, &mut pos, 5)?;
            ctx.max_size = new_size;
            while ctx.current_size > ctx.max_size {
                if let Some(old) = ctx.dynamic.pop_back() { ctx.current_size -= old.size(); }
            }
        } else {
            let idx = decode_int(data, &mut pos, 4)?;
            let name = if idx == 0 { decode_str(data, &mut pos)? } else {
                ctx.lookup(idx).ok_or_else(|| format!("invalid literal name index {idx}"))?.name
            };
            let value = decode_str(data, &mut pos)?;
            out.push(HeaderField { name, value });
        }
    }
    Ok(out)
}
