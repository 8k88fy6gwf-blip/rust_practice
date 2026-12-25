//! Project 54: Static Analysis Linter & Auto-Formatter

#[derive(Debug, Clone)]
pub enum Doc {
    Nil,
    Text(String),
    Line,
    HardLine,
    Concat(Box<Doc>, Box<Doc>),
    Nest(usize, Box<Doc>),
    Group(Box<Doc>),
}

pub fn nil() -> Doc {
    Doc::Nil
}

pub fn text(s: &str) -> Doc {
    Doc::Text(s.to_string())
}

pub fn line() -> Doc {
    Doc::Line
}

pub fn hardline() -> Doc {
    Doc::HardLine
}

pub fn concat(a: Doc, b: Doc) -> Doc {
    Doc::Concat(Box::new(a), Box::new(b))
}

pub fn nest(indent: usize, d: Doc) -> Doc {
    Doc::Nest(indent, Box::new(d))
}

pub fn group(d: Doc) -> Doc {
    Doc::Group(Box::new(d))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Flat,
    Break,
}

fn fits(mut rem: isize, stack: &[(usize, Mode, &Doc)]) -> bool {
    let mut work: Vec<(usize, Mode, &Doc)> = stack.to_vec();
    while rem >= 0 {
        let Some((indent, mode, doc)) = work.pop() else {
            return true;
        };
        match doc {
            Doc::Nil => {}
            Doc::Text(s) => rem -= s.len() as isize,
            Doc::Line => match mode {
                Mode::Flat => rem -= 1,
                Mode::Break => return true,
            },
            Doc::HardLine => return true,
            Doc::Concat(a, b) => {
                work.push((indent, mode, b));
                work.push((indent, mode, a));
            }
            Doc::Nest(n, d) => work.push((indent + n, mode, d)),
            Doc::Group(d) => work.push((indent, Mode::Flat, d)),
        }
    }
    false
}

/// Renders `doc` targeting a maximum column width of `width`.
pub fn render(doc: &Doc, width: usize) -> String {
    let mut out = String::new();
    let mut col = 0_usize;
    let mut stack = vec![(0_usize, Mode::Break, doc)];

    while let Some((indent, mode, cur)) = stack.pop() {
        match cur {
            Doc::Nil => {}
            Doc::Text(s) => {
                out.push_str(s);
                col += s.len();
            }
            Doc::Line => match mode {
                Mode::Flat => {
                    out.push(' ');
                    col += 1;
                }
                Mode::Break => {
                    out.push('\n');
                    for _ in 0..indent {
                        out.push(' ');
                    }
                    col = indent;
                }
            },
            Doc::HardLine => {
                out.push('\n');
                for _ in 0..indent {
                    out.push(' ');
                }
                col = indent;
            }
            Doc::Concat(a, b) => {
                stack.push((indent, mode, b));
                stack.push((indent, mode, a));
            }
            Doc::Nest(n, d) => {
                stack.push((indent + n, mode, d));
            }
            Doc::Group(d) => {
                let rem = width as isize - col as isize;
                stack.push((indent, Mode::Flat, d));
                if !fits(rem, &stack) {
                    stack.pop();
                    stack.push((indent, Mode::Break, d));
                }
            }
        }
    }
    out
}
