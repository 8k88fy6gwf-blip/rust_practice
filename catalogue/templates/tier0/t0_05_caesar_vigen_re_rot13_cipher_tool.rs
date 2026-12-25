//! Project 0.05: Caesar, Vigenère & ROT13 Cipher Tool.
//!
//! Classical substitution ciphers preserving ASCII letter case and leaving
//! non-ASCII characters and punctuation untouched.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CipherError {
    EmptyKey,
    InvalidKeyChar(char),
}

/// Shift ASCII alphabetic characters by `shift` (may be negative or > 26).
pub fn caesar(text: &str, shift: i32) -> String {
    let _ = (text, shift);
    todo!()
}

/// Apply the self-inverse ROT13 cipher.
pub fn rot13(text: &str) -> String {
    let _ = text;
    todo!()
}

/// Encrypt or decrypt using the Vigenère cipher with an ASCII alphabetic key.
pub fn vigenere(text: &str, key: &str, decrypt: bool) -> Result<String, CipherError> {
    let _ = (text, key, decrypt);
    todo!()
}
