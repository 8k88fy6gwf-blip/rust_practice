//! Starter for Rope, PieceTable, and GapBuffer text editors.

#[derive(Debug, Clone)]
pub enum Rope { Leaf(String), Node(Box<Rope>, Box<Rope>, usize) }
impl Rope {
    pub fn new() -> Self { todo!() }
    pub fn from_str(s: &str) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn concat(a: Rope, b: Rope) -> Rope { todo!() }
    pub fn split(&self, at: usize) -> (Rope, Rope) { todo!() }
    pub fn insert(&mut self, pos: usize, text: &str) { todo!() }
    pub fn delete(&mut self, pos: usize, len: usize) { todo!() }
    pub fn to_string(&self) -> String { todo!() }
}

#[derive(Debug, Clone)]
pub struct PieceTable { orig: String, add: String, pieces: Vec<(usize, usize, usize)> }
impl PieceTable {
    pub fn new(initial: &str) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn insert(&mut self, pos: usize, text: &str) { todo!() }
    pub fn append(&mut self, text: &str) { todo!() }
    pub fn delete(&mut self, pos: usize, len: usize) { todo!() }
    pub fn to_string(&self) -> String { todo!() }
}

#[derive(Debug, Clone)]
pub struct GapBuffer { buf: Vec<u8>, gap_start: usize, gap_end: usize }
impl GapBuffer {
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn from_str(s: &str, extra_capacity: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn move_gap(&mut self, pos: usize) { todo!() }
    pub fn insert(&mut self, pos: usize, text: &str) { todo!() }
    pub fn insert_char(&mut self, c: char) { todo!() }
    pub fn backspace(&mut self) -> Option<char> { todo!() }
    pub fn delete(&mut self) -> Option<char> { todo!() }
    pub fn to_string(&self) -> String { todo!() }
}
