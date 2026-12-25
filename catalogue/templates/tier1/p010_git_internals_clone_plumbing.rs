//! Project 10 — Git Internals Clone (Plumbing Core)
//!
//! Pure-`std` Git object framing (`blob`/`tree`/`commit`), FIPS 180-4 SHA-1,
//! and lowercase hex encoding matching `git hash-object`.

/// Git object kind stored in `.git/objects/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Blob,
    Tree,
    Commit,
}

impl ObjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ObjectKind::Blob => "blob",
            ObjectKind::Tree => "tree",
            ObjectKind::Commit => "commit",
        }
    }
}

/// Formats a Git object as `<kind> <byte_len>\0<payload>`.
pub fn format_object(kind: ObjectKind, payload: &[u8]) -> Vec<u8> {
    todo!("build header '<kind> <len>\\0' followed by payload bytes")
}

/// Parses a framed Git object back into `(ObjectKind, payload_slice)` without copying.
pub fn parse_object<'a>(raw: &'a [u8]) -> Result<(ObjectKind, &'a [u8]), String> {
    todo!("split at first NUL byte, parse kind/length, verify payload length matches")
}

/// Computes the 20-byte SHA-1 digest (FIPS 180-4) of `data`.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    todo!("implement SHA-1 padding and 80-round compression")
}

/// Encodes bytes as lowercase hexadecimal.
pub fn hex_encode(bytes: &[u8]) -> String {
    todo!("format each byte as two lowercase hex digits")
}

/// Computes the 40-char hex Git object ID for `(kind, payload)`.
pub fn hash_object(kind: ObjectKind, payload: &[u8]) -> String {
    todo!("hex_encode(&sha1(&format_object(kind, payload)))")
}
