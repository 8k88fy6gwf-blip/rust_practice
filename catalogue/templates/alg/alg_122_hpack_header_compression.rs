//! Starter for HPACK header compression.
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderField { pub name: String, pub value: String }
impl HeaderField { pub fn new(name: &str, value: &str) -> Self { todo!() } }
pub const STATIC_TABLE: &[(&str, &str)] = &[];
pub fn encode_int(out: &mut Vec<u8>, prefix_bits: u8, prefix_val: u8, value: usize) { todo!() }
pub fn decode_int(data: &[u8], pos: &mut usize, prefix_bits: u8) -> Result<usize, String> { todo!() }
#[derive(Debug, Clone)]
pub struct HpackContext { pub dynamic: VecDeque<HeaderField>, pub max_size: usize, pub current_size: usize }
impl HpackContext {
    pub fn new(max_size: usize) -> Self { todo!() }
    pub fn encode_headers(&mut self, headers: &[HeaderField]) -> Vec<u8> { todo!() }
}
pub fn decode_headers(data: &[u8], max_size: usize) -> Result<Vec<HeaderField>, String> { todo!() }
