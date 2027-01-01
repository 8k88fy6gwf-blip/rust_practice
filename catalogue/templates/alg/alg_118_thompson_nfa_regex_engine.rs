//! Starter for Thompson NFA regex engine.

#[derive(Debug, Clone)]
pub struct Regex { pub pattern: String }
impl Regex {
    pub fn compile(pattern: &str) -> Result<Self, String> { todo!() }
    pub fn is_match(&self, text: &str) -> bool { todo!() }
}
pub fn full_match(pattern: &str, text: &str) -> Result<bool, String> { todo!() }
