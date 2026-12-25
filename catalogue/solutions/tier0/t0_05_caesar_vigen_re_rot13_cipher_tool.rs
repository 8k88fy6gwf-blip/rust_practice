//! Project 0.05: Caesar, Vigenère & ROT13 Cipher Tool — Reference Solution.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CipherError {
    EmptyKey,
    InvalidKeyChar(char),
}

fn shift_ascii_char(c: char, shift: i32) -> char {
    let base = if c.is_ascii_lowercase() {
        b'a'
    } else if c.is_ascii_uppercase() {
        b'A'
    } else {
        return c;
    };
    let offset = (c as u8 - base) as i32;
    let rotated = (offset + shift).rem_euclid(26) as u8;
    (base + rotated) as char
}

pub fn caesar(text: &str, shift: i32) -> String {
    text.chars().map(|c| shift_ascii_char(c, shift)).collect()
}

pub fn rot13(text: &str) -> String {
    caesar(text, 13)
}

pub fn vigenere(text: &str, key: &str, decrypt: bool) -> Result<String, CipherError> {
    if key.is_empty() {
        return Err(CipherError::EmptyKey);
    }
    let mut shifts = Vec::with_capacity(key.len());
    for c in key.chars() {
        if !c.is_ascii_alphabetic() {
            return Err(CipherError::InvalidKeyChar(c));
        }
        shifts.push((c.to_ascii_lowercase() as u8 - b'a') as i32);
    }

    let mut key_idx = 0usize;
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let s = shifts[key_idx % shifts.len()];
            out.push(shift_ascii_char(c, if decrypt { -s } else { s }));
            key_idx += 1;
        } else {
            out.push(c);
        }
    }
    Ok(out)
}
