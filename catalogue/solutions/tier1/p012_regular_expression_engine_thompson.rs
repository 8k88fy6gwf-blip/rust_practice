//! Project 12 — Regular Expression Engine (Thompson NFA) — Reference Solution

/// Errors returned when compiling an invalid regular expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegexError {
    EmptyPattern,
    UnmatchedParen,
    UnexpectedQuantifier(char),
    EmptyBranch,
}

/// Compiled Thompson NFA regular expression (full-string anchored match).
#[derive(Debug, Clone)]
pub struct Regex {
    states: Vec<State>,
    start: usize,
}

#[derive(Debug, Clone)]
enum State {
    Char(char, usize),
    Any(usize),
    Split(usize, usize),
    Match,
}

struct Frag {
    start: usize,
    outs: Vec<(usize, bool)>, // (state_idx, is_second_branch)
}

struct Compiler {
    states: Vec<State>,
    chars: Vec<char>,
    pos: usize,
}

impl Compiler {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn patch(&mut self, outs: &[(usize, bool)], target: usize) {
        for &(idx, second) in outs {
            match &mut self.states[idx] {
                State::Char(_, next) | State::Any(next) => *next = target,
                State::Split(a, b) => {
                    if second {
                        *b = target;
                    } else {
                        *a = target;
                    }
                }
                State::Match => {}
            }
        }
    }

    fn parse_alt(&mut self) -> Result<Frag, RegexError> {
        let mut lhs = self.parse_concat()?;
        while self.peek() == Some('|') {
            self.bump();
            let rhs = self.parse_concat()?;
            let split = self.states.len();
            self.states.push(State::Split(lhs.start, rhs.start));
            let mut outs = lhs.outs;
            outs.extend(rhs.outs);
            lhs = Frag { start: split, outs };
        }
        Ok(lhs)
    }

    fn parse_concat(&mut self) -> Result<Frag, RegexError> {
        let mut acc: Option<Frag> = None;
        while let Some(ch) = self.peek() {
            if ch == ')' || ch == '|' {
                break;
            }
            let atom = self.parse_repeat()?;
            acc = Some(match acc {
                None => atom,
                Some(prev) => {
                    self.patch(&prev.outs, atom.start);
                    Frag {
                        start: prev.start,
                        outs: atom.outs,
                    }
                }
            });
        }
        acc.ok_or(RegexError::EmptyBranch)
    }

    fn parse_repeat(&mut self) -> Result<Frag, RegexError> {
        let frag = self.parse_atom()?;
        match self.peek() {
            Some('*') => {
                self.bump();
                let split = self.states.len();
                self.states.push(State::Split(frag.start, 0));
                self.patch(&frag.outs, split);
                Ok(Frag {
                    start: split,
                    outs: vec![(split, true)],
                })
            }
            Some('+') => {
                self.bump();
                let split = self.states.len();
                self.states.push(State::Split(frag.start, 0));
                self.patch(&frag.outs, split);
                Ok(Frag {
                    start: frag.start,
                    outs: vec![(split, true)],
                })
            }
            Some('?') => {
                self.bump();
                let split = self.states.len();
                self.states.push(State::Split(frag.start, 0));
                let mut outs = frag.outs;
                outs.push((split, true));
                Ok(Frag { start: split, outs })
            }
            _ => Ok(frag),
        }
    }

    fn parse_atom(&mut self) -> Result<Frag, RegexError> {
        let ch = self.bump().ok_or(RegexError::EmptyPattern)?;
        match ch {
            '(' => {
                let inner = self.parse_alt()?;
                if self.bump() != Some(')') {
                    return Err(RegexError::UnmatchedParen);
                }
                Ok(inner)
            }
            ')' => Err(RegexError::UnmatchedParen),
            '*' | '+' | '?' => Err(RegexError::UnexpectedQuantifier(ch)),
            '.' => {
                let idx = self.states.len();
                self.states.push(State::Any(0));
                Ok(Frag {
                    start: idx,
                    outs: vec![(idx, false)],
                })
            }
            lit => {
                let idx = self.states.len();
                self.states.push(State::Char(lit, 0));
                Ok(Frag {
                    start: idx,
                    outs: vec![(idx, false)],
                })
            }
        }
    }
}

impl Regex {
    /// Compiles `pattern` into a Thompson NFA.
    pub fn compile(pattern: &str) -> Result<Self, RegexError> {
        if pattern.is_empty() {
            return Err(RegexError::EmptyPattern);
        }
        let mut c = Compiler {
            states: Vec::new(),
            chars: pattern.chars().collect(),
            pos: 0,
        };
        let frag = c.parse_alt()?;
        if c.peek().is_some() {
            return Err(RegexError::UnmatchedParen);
        }
        let match_state = c.states.len();
        c.states.push(State::Match);
        c.patch(&frag.outs, match_state);
        Ok(Self {
            states: c.states,
            start: frag.start,
        })
    }

    fn add_state(&self, list: &mut Vec<usize>, seen: &mut [u32], gen: u32, idx: usize) {
        if seen[idx] == gen {
            return;
        }
        seen[idx] = gen;
        match self.states[idx] {
            State::Split(a, b) => {
                self.add_state(list, seen, gen, a);
                self.add_state(list, seen, gen, b);
            }
            _ => list.push(idx),
        }
    }

    /// Returns `true` if `text` matches the entire pattern (anchored `^...$`).
    pub fn is_match(&self, text: &str) -> bool {
        let mut seen = vec![0u32; self.states.len()];
        let mut gen = 1u32;
        let mut cur = Vec::new();
        let mut next = Vec::new();
        self.add_state(&mut cur, &mut seen, gen, self.start);

        for ch in text.chars() {
            gen = gen.wrapping_add(1).max(1);
            next.clear();
            for &s in &cur {
                match self.states[s] {
                    State::Char(c, out) if c == ch => {
                        self.add_state(&mut next, &mut seen, gen, out);
                    }
                    State::Any(out) => {
                        self.add_state(&mut next, &mut seen, gen, out);
                    }
                    _ => {}
                }
            }
            std::mem::swap(&mut cur, &mut next);
            if cur.is_empty() {
                return false;
            }
        }

        cur.iter().any(|&s| matches!(self.states[s], State::Match))
    }
}
