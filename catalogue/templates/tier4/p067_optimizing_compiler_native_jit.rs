//! Project 67: Optimizing Compiler & Native JIT Engine
//!
//! SSA-form intermediate representation with constant folding, algebraic
//! simplification, copy propagation, dead-code elimination, and evaluation.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inst {
    Const(ValueId, i64),
    Copy(ValueId, ValueId),
    BinOp(ValueId, BinOp, ValueId, ValueId),
    Ret(ValueId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SsaError {
    UndefinedValue(ValueId),
    DivisionByZero,
    NoReturn,
}

/// Folds constant operations, propagates copies, and applies basic algebraic identities
/// (`x + 0`, `x - 0`, `x * 1`, `x * 0`). Preserves division-by-zero traps.
pub fn constant_fold(insts: &[Inst]) -> Vec<Inst> {
    let _ = insts;
    todo!("implement SSA constant folding and copy propagation")
}

/// Removes instructions whose defined values are not transitively used by `Ret`
/// (preserving `Div` instructions that could trap on zero).
pub fn dead_code_elim(insts: &[Inst]) -> Vec<Inst> {
    let _ = insts;
    todo!("implement backward liveness dead-code elimination")
}

/// Evaluates an SSA instruction sequence with optional external parameter bindings.
pub fn eval_ssa(insts: &[Inst], params: &[(ValueId, i64)]) -> Result<i64, SsaError> {
    let _ = (insts, params);
    todo!("interpret SSA instructions and return Ret value")
}
