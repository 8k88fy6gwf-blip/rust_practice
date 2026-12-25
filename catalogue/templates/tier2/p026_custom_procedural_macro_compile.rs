//! Project 26: Custom Procedural Macro & Compile-Time DSL Crate
//!
//! Model the AST-parsing and code-generation core of a `#[derive(WireEncode)]`
//! procedural macro in pure `std`. Parse a simplified struct spec with optional
//! `#[wire(skip)]` and `#[wire(tag = N)]` attributes, then emit Rust encode code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    U8,
    U32,
    U64,
    Bool,
    String,
    Bytes,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub name: String,
    pub ty: FieldType,
    pub skip: bool,
    pub tag: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructSpec {
    pub name: String,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    MissingStructHeader,
    UnclosedBrace,
    InvalidField(String),
    InvalidAttribute(String),
}

/// Parse a simplified struct definition such as:
/// ```text
/// struct Packet {
///     #[wire(tag = 1)]
///     id: u32,
///     #[wire(skip)]
///     cached: bool,
///     payload: Vec<u8>,
/// }
/// ```
pub fn parse_struct_spec(src: &str) -> Result<StructSpec, SpecError> {
    todo!()
}

/// Generate a Rust `impl WireEncode for <Name>` block for `spec`.
/// Skipped fields must not appear in the generated `encode_into` body.
pub fn generate_wire_encode(spec: &StructSpec) -> String {
    todo!()
}
