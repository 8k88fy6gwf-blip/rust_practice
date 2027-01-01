//! Thompson NFA regex compiler and simulator (literals, ., *, +, ?, concat, |, groups).

#[derive(Debug, Clone, Default)]
struct State { eps: Vec<usize>, trans: Vec<(Option<u8>, usize)> }

#[derive(Debug, Clone)]
pub struct Regex {
    pub pattern: String,
    states: Vec<State>,
    start: usize,
    accept: usize,
}

#[derive(Debug, Clone, Copy)]
struct Frag { start: usize, end: usize }
struct Parser<'a> { pattern: &'a [u8], pos: usize, states: Vec<State> }

impl<'a> Parser<'a> {
    fn new_state(&mut self) -> usize { self.states.push(State::default()); self.states.len() - 1 }
    fn eps(&mut self, from: usize, to: usize) { self.states[from].eps.push(to); }
    fn epsilon(&mut self) -> Frag { let s = self.new_state(); let e = self.new_state(); self.eps(s, e); Frag { start: s, end: e } }
    fn literal(&mut self, byte: Option<u8>) -> Frag {
        let s = self.new_state(); let e = self.new_state();
        self.states[s].trans.push((byte, e));
        Frag { start: s, end: e }
    }
    fn parse_alt(&mut self) -> Result<Frag, String> {
        let mut left = self.parse_concat()?;
        while self.pos < self.pattern.len() && self.pattern[self.pos] == b'|' {
            self.pos += 1;
            let right = self.parse_concat()?;
            let s = self.new_state(); let e = self.new_state();
            self.eps(s, left.start); self.eps(s, right.start);
            self.eps(left.end, e); self.eps(right.end, e);
            left = Frag { start: s, end: e };
        }
        Ok(left)
    }
    fn parse_concat(&mut self) -> Result<Frag, String> {
        let mut frag: Option<Frag> = None;
        while self.pos < self.pattern.len() {
            let c = self.pattern[self.pos];
            if c == b')' || c == b'|' { break; }
            let atom = self.parse_atom()?;
            frag = Some(match frag {
                None => atom,
                Some(prev) => { self.eps(prev.end, atom.start); Frag { start: prev.start, end: atom.end } }
            });
        }
        Ok(frag.unwrap_or_else(|| self.epsilon()))
    }
    fn parse_atom(&mut self) -> Result<Frag, String> {
        let c = self.pattern[self.pos];
        let mut frag = if c == b'(' {
            self.pos += 1;
            let inner = self.parse_alt()?;
            if self.pos >= self.pattern.len() || self.pattern[self.pos] != b')' {
                return Err("unclosed group".into());
            }
            self.pos += 1;
            inner
        } else if c == b'.' {
            self.pos += 1;
            self.literal(None)
        } else if c == b'\\' {
            self.pos += 1;
            if self.pos >= self.pattern.len() { return Err("trailing escape".into()); }
            let lit = self.pattern[self.pos]; self.pos += 1;
            self.literal(Some(lit))
        } else if c == b'*' || c == b'+' || c == b'?' || c == b')' {
            return Err(format!("unexpected '{}'", c as char));
        } else {
            self.pos += 1;
            self.literal(Some(c))
        };
        if self.pos < self.pattern.len() {
            let q = self.pattern[self.pos];
            if q == b'*' || q == b'+' || q == b'?' {
                self.pos += 1;
                let s = self.new_state(); let e = self.new_state();
                self.eps(s, frag.start);
                match q {
                    b'*' => { self.eps(s, e); self.eps(frag.end, frag.start); self.eps(frag.end, e); }
                    b'+' => { self.eps(frag.end, frag.start); self.eps(frag.end, e); }
                    _ => { self.eps(s, e); self.eps(frag.end, e); }
                }
                frag = Frag { start: s, end: e };
            }
        }
        Ok(frag)
    }
}

impl Regex {
    pub fn compile(pattern: &str) -> Result<Self, String> {
        let mut p = Parser { pattern: pattern.as_bytes(), pos: 0, states: Vec::new() };
        let frag = p.parse_alt()?;
        if p.pos != p.pattern.len() { return Err(format!("unexpected trailing input at {}", p.pos)); }
        Ok(Self { pattern: pattern.to_string(), states: p.states, start: frag.start, accept: frag.end })
    }
    fn closure(&self, seeds: Vec<usize>) -> Vec<usize> {
        let mut seen = vec![false; self.states.len()];
        let mut stack = seeds;
        let mut out = Vec::new();
        while let Some(s) = stack.pop() {
            if s >= self.states.len() || seen[s] { continue; }
            seen[s] = true;
            out.push(s);
            for &e in &self.states[s].eps { if !seen[e] { stack.push(e); } }
        }
        out
    }
    pub fn is_match(&self, text: &str) -> bool {
        let start_set = self.closure(vec![self.start]);
        let mut active = start_set.clone();
        for byte in text.bytes() {
            if active.contains(&self.accept) { return true; }
            let mut seeds = Vec::new();
            for &s in &active {
                for &(matcher, target) in &self.states[s].trans {
                    if matcher.map_or(true, |m| m == byte) { seeds.push(target); }
                }
            }
            let mut next = self.closure(seeds);
            next.extend(start_set.iter().copied());
            active = next;
        }
        active.contains(&self.accept)
    }
}

pub fn full_match(pattern: &str, text: &str) -> Result<bool, String> {
    let re = Regex::compile(pattern)?;
    let anchored = format!("^({})$", pattern);
    let _ = anchored;
    // Full match: all bytes must be consumed and NFA accept in final closure.
    let start_set = re.closure(vec![re.start]);
    if text.is_empty() { return Ok(start_set.contains(&re.accept)); }
    let mut active = start_set;
    for byte in text.bytes() {
        let mut seeds = Vec::new();
        for &s in &active {
            for &(matcher, target) in &re.states[s].trans {
                if matcher.map_or(true, |m| m == byte) { seeds.push(target); }
            }
        }
        active = re.closure(seeds);
        if active.is_empty() { return Ok(false); }
    }
    Ok(active.contains(&re.accept))
}
