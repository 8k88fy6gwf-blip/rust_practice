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

fn pop(stack: &mut Vec<ValType>) -> Result<ValType, ValidationError> {
    stack.pop().ok_or(ValidationError::StackUnderflow)
}

fn pop_expect(stack: &mut Vec<ValType>, expected: ValType) -> Result<(), ValidationError> {
    let found = pop(stack)?;
    if found == expected {
        Ok(())
    } else {
        Err(ValidationError::TypeMismatch { expected, found })
    }
}

/// Validates that `body` respects operand types, local indices, and `spec.results`.
pub fn validate_function(spec: &FuncSpec, body: &[Instr]) -> Result<(), ValidationError> {
    let mut locals = spec.params.clone();
    locals.extend_from_slice(&spec.locals);
    let mut stack = Vec::new();

    for &instr in body {
        match instr {
            Instr::Const(ty) => stack.push(ty),
            Instr::Add(ty) | Instr::Sub(ty) => {
                pop_expect(&mut stack, ty)?;
                pop_expect(&mut stack, ty)?;
                stack.push(ty);
            }
            Instr::Eq(ty) => {
                pop_expect(&mut stack, ty)?;
                pop_expect(&mut stack, ty)?;
                stack.push(ValType::I32);
            }
            Instr::Drop => {
                pop(&mut stack)?;
            }
            Instr::Select => {
                pop_expect(&mut stack, ValType::I32)?;
                let else_ty = pop(&mut stack)?;
                let then_ty = pop(&mut stack)?;
                if then_ty != else_ty {
                    return Err(ValidationError::SelectMismatch { then_ty, else_ty });
                }
                stack.push(then_ty);
            }
            Instr::LocalGet(idx) => {
                let &ty = locals.get(idx).ok_or(ValidationError::InvalidLocal(idx))?;
                stack.push(ty);
            }
            Instr::LocalSet(idx) => {
                let &ty = locals.get(idx).ok_or(ValidationError::InvalidLocal(idx))?;
                pop_expect(&mut stack, ty)?;
            }
        }
    }

    if stack != spec.results {
        return Err(ValidationError::ResultMismatch {
            expected: spec.results.clone(),
            found: stack,
        });
    }
    Ok(())
}
