//! Project 83: WebAssembly Runtime & Optimizing JIT Compiler
//!
//! Pure-`std` WebAssembly operand stack-type validator for straight-line bytecode functions.

/// Core WebAssembly value types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValType {
    I32,
    I64,
    F32,
    F64,
}

/// Subset of WebAssembly instructions for stack-type validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instr {
    Const(ValType),
    Add(ValType),
    Sub(ValType),
    Eq(ValType),
    Drop,
    Select,
    LocalGet(usize),
    LocalSet(usize),
}

/// Function type signature (parameter types, local-only types, result types).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FuncSpec {
    pub params: Vec<ValType>,
    pub locals: Vec<ValType>,
    pub results: Vec<ValType>,
}

/// Validation failure reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    StackUnderflow,
    TypeMismatch { expected: ValType, found: ValType },
    SelectMismatch { then_ty: ValType, else_ty: ValType },
    InvalidLocal(usize),
    ResultMismatch { expected: Vec<ValType>, found: Vec<ValType> },
}

/// Validates that `body` respects operand types, local indices, and `spec.results`.
pub fn validate_function(spec: &FuncSpec, body: &[Instr]) -> Result<(), ValidationError> {
    let _ = (spec, body);
    todo!("simulate abstract operand type stack over body instructions")
}
