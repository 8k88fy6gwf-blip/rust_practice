//! Rope binary tree, piece table, and gap buffer text-editor data structures.

#[derive(Debug, Clone)]
pub enum Rope { Leaf(String), Node(Box<Rope>, Box<Rope>, usize) }

impl Rope {
    pub fn new() -> Self { Rope::Leaf(String::new()) }
    pub fn from_str(s: &str) -> Self { Rope::Leaf(s.to_string()) }
    pub fn len(&self) -> usize {
        match self { Rope::Leaf(s) => s.len(), Rope::Node(_, _, l) => *l }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn concat(a: Rope, b: Rope) -> Rope {
        let l = a.len() + b.len();
        if a.len() == 0 { return b; }
        if b.len() == 0 { return a; }
        Rope::Node(Box::new(a), Box::new(b), l)
    }
    pub fn split(&self, at: usize) -> (Rope, Rope) {
        let at = at.min(self.len());
        match self {
            Rope::Leaf(s) => (Rope::Leaf(s[..at].to_string()), Rope::Leaf(s[at..].to_string())),
            Rope::Node(a, b, _) => {
                let al = a.len();
                if at < al {
                    let (x, y) = a.split(at);
                    (x, Rope::concat(y, (**b).clone()))
                } else {
                    let (x, y) = b.split(at - al);
                    (Rope::concat((**a).clone(), x), y)
                }
            }
        }
    }
    pub fn insert(&mut self, pos: usize, text: &str) {
        let old = std::mem::replace(self, Rope::new());
        let (a, b) = old.split(pos);
        *self = Rope::concat(Rope::concat(a, Rope::from_str(text)), b);
    }
    pub fn delete(&mut self, pos: usize, len: usize) {
        let old = std::mem::replace(self, Rope::new());
        let (a, rest) = old.split(pos);
        let (_, c) = rest.split(len);
        *self = Rope::concat(a, c);
    }
    pub fn to_string(&self) -> String {
        let mut out = String::new();
        self.collect(&mut out);
        out
    }
    fn collect(&self, out: &mut String) {
        match self {
            Rope::Leaf(s) => out.push_str(s),
            Rope::Node(a, b, _) => { a.collect(out); b.collect(out); }
        }
    }
}
impl Default for Rope { fn default() -> Self { Self::new() } }

#[derive(Debug, Clone, Copy)]
struct Piece { source: usize, start: usize, len: usize }

#[derive(Debug, Clone)]
pub struct PieceTable { orig: String, add: String, pieces: Vec<Piece> }

impl PieceTable {
    pub fn new(initial: &str) -> Self {
        let orig = initial.to_string();
        let len = orig.len();
        Self { orig, add: String::new(), pieces: if len > 0 { vec![Piece { source: 0, start: 0, len }] } else { vec![] } }
    }
    pub fn len(&self) -> usize { self.pieces.iter().map(|p| p.len).sum() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    fn split_piece(&mut self, pos: usize) -> usize {
        let mut acc = 0;
        for i in 0..self.pieces.len() {
            let p = self.pieces[i];
            if pos == acc { return i; }
            if pos == acc + p.len { return i + 1; }
            if pos > acc && pos < acc + p.len {
                let left = pos - acc;
                let right = p.len - left;
                let second = Piece { source: p.source, start: p.start + left, len: right };
                self.pieces[i].len = left;
                self.pieces.insert(i + 1, second);
                return i + 1;
            }
            acc += p.len;
        }
        self.pieces.len()
    }
    pub fn insert(&mut self, pos: usize, text: &str) {
        let pos = pos.min(self.len());
        if text.is_empty() { return; }
        let idx = self.split_piece(pos);
        let start = self.add.len();
        self.add.push_str(text);
        self.pieces.insert(idx, Piece { source: 1, start, len: text.len() });
    }
    pub fn append(&mut self, text: &str) { let n = self.len(); self.insert(n, text); }
    pub fn delete(&mut self, pos: usize, len: usize) {
        let total = self.len();
        if pos >= total || len == 0 { return; }
        let end = (pos + len).min(total);
        let i = self.split_piece(pos);
        let j = self.split_piece(end);
        self.pieces.drain(i..j);
    }
    pub fn to_string(&self) -> String {
        let mut out = String::new();
        for p in &self.pieces {
            let src = if p.source == 0 { &self.orig } else { &self.add };
            out.push_str(&src[p.start..p.start + p.len]);
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct GapBuffer { buf: Vec<u8>, gap_start: usize, gap_end: usize }

impl GapBuffer {
    pub fn new(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self { buf: vec![0; cap], gap_start: 0, gap_end: cap }
    }
    pub fn from_str(s: &str, extra_capacity: usize) -> Self {
        let cap = s.len() + extra_capacity.max(1);
        let mut buf = vec![0; cap];
        buf[..s.len()].copy_from_slice(s.as_bytes());
        Self { buf, gap_start: s.len(), gap_end: cap }
    }
    pub fn len(&self) -> usize { self.buf.len() - (self.gap_end - self.gap_start) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    fn grow(&mut self, need: usize) {
        let content = self.len();
        let mut new_cap = self.buf.len() * 2 + need + 1;
        if new_cap < content + need { new_cap = content + need; }
        let mut fresh = vec![0u8; new_cap];
        fresh[..self.gap_start].copy_from_slice(&self.buf[..self.gap_start]);
        let right_len = self.buf.len() - self.gap_end;
        let right_dst = new_cap - right_len;
        fresh[right_dst..].copy_from_slice(&self.buf[self.gap_end..]);
        self.buf = fresh;
        self.gap_start = content;
        self.gap_end = right_dst;
    }
    pub fn move_gap(&mut self, pos: usize) {
        let pos = pos.min(self.len());
        while self.gap_start > pos {
            self.gap_start -= 1;
            self.gap_end -= 1;
            self.buf[self.gap_end] = self.buf[self.gap_start];
        }
        while self.gap_start < pos {
            self.buf[self.gap_start] = self.buf[self.gap_end];
            self.gap_start += 1;
            self.gap_end += 1;
        }
    }
    pub fn insert(&mut self, pos: usize, text: &str) {
        self.move_gap(pos);
        let bytes = text.as_bytes();
        if self.gap_end - self.gap_start < bytes.len() { self.grow(bytes.len()); }
        self.buf[self.gap_start..self.gap_start + bytes.len()].copy_from_slice(bytes);
        self.gap_start += bytes.len();
    }
    pub fn insert_char(&mut self, c: char) {
        let mut b = [0u8; 4];
        let s = c.encode_utf8(&mut b);
        let pos = self.gap_start;
        self.insert(pos, s);
    }
    pub fn backspace(&mut self) -> Option<char> {
        if self.gap_start == 0 { return None; }
        let mut start = self.gap_start - 1;
        while start > 0 && (self.buf[start] & 0xC0) == 0x80 { start -= 1; }
        let ch = String::from_utf8_lossy(&self.buf[start..self.gap_start]).chars().next()?;
        self.gap_start = start;
        Some(ch)
    }
    pub fn delete(&mut self) -> Option<char> {
        if self.gap_end >= self.buf.len() { return None; }
        let mut end = self.gap_end + 1;
        while end < self.buf.len() && (self.buf[end] & 0xC0) == 0x80 { end += 1; }
        let ch = String::from_utf8_lossy(&self.buf[self.gap_end..end]).chars().next()?;
        self.gap_end = end;
        Some(ch)
    }
    pub fn to_string(&self) -> String {
        let mut bytes = Vec::with_capacity(self.len());
        bytes.extend_from_slice(&self.buf[..self.gap_start]);
        bytes.extend_from_slice(&self.buf[self.gap_end..]);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}
