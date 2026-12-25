//! Project 67: Optimizing Compiler & Native JIT Engine
//!
//! SSA-form intermediate representation with constant folding, algebraic
//! simplification, copy propagation, dead-code elimination, and evaluation.

use std::collections::{BTreeMap, BTreeSet};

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

fn resolve(mut id: ValueId, copies: &BTreeMap<ValueId, ValueId>) -> ValueId {
    while let Some(&src) = copies.get(&id) {
        id = src;
    }
    id
}

/// Folds constant operations, propagates copies, and applies basic algebraic identities
/// (`x + 0`, `x - 0`, `x * 1`, `x * 0`). Preserves division-by-zero traps.
pub fn constant_fold(insts: &[Inst]) -> Vec<Inst> {
    let mut consts: BTreeMap<ValueId, i64> = BTreeMap::new();
    let mut copies: BTreeMap<ValueId, ValueId> = BTreeMap::new();
    let mut out = Vec::with_capacity(insts.len());

    for inst in insts {
        match *inst {
            Inst::Const(dst, val) => {
                consts.insert(dst, val);
                out.push(Inst::Const(dst, val));
            }
            Inst::Copy(dst, src) => {
                let r = resolve(src, &copies);
                if let Some(&val) = consts.get(&r) {
                    consts.insert(dst, val);
                    out.push(Inst::Const(dst, val));
                } else {
                    copies.insert(dst, r);
                    out.push(Inst::Copy(dst, r));
                }
            }
            Inst::BinOp(dst, op, lhs, rhs) => {
                let l = resolve(lhs, &copies);
                let r = resolve(rhs, &copies);
                let lc = consts.get(&l).copied();
                let rc = consts.get(&r).copied();

                let folded = match (op, lc, rc) {
                    (BinOp::Add, Some(a), Some(b)) => Some(a.wrapping_add(b)),
                    (BinOp::Sub, Some(a), Some(b)) => Some(a.wrapping_sub(b)),
                    (BinOp::Mul, Some(a), Some(b)) => Some(a.wrapping_mul(b)),
                    (BinOp::Div, Some(a), Some(b)) if b != 0 => Some(a.wrapping_div(b)),
                    (BinOp::Mul, Some(0), _) | (BinOp::Mul, _, Some(0)) => Some(0),
                    _ if op == BinOp::Sub && l == r => Some(0),
                    _ => None,
                };

                if let Some(val) = folded {
                    consts.insert(dst, val);
                    out.push(Inst::Const(dst, val));
                } else if (op == BinOp::Add && rc == Some(0))
                    || (op == BinOp::Sub && rc == Some(0))
                    || (op == BinOp::Mul && rc == Some(1))
                    || (op == BinOp::Div && rc == Some(1))
                {
                    copies.insert(dst, l);
                    out.push(Inst::Copy(dst, l));
                } else if (op == BinOp::Add && lc == Some(0)) || (op == BinOp::Mul && lc == Some(1))
                {
                    copies.insert(dst, r);
                    out.push(Inst::Copy(dst, r));
                } else {
                    out.push(Inst::BinOp(dst, op, l, r));
                }
            }
            Inst::Ret(id) => {
                out.push(Inst::Ret(resolve(id, &copies)));
            }
        }
    }
    out
}

/// Removes instructions whose defined values are not transitively used by `Ret`
/// (preserving `Div` instructions that could trap on zero).
pub fn dead_code_elim(insts: &[Inst]) -> Vec<Inst> {
    let mut live = BTreeSet::new();
    let mut keep = vec![false; insts.len()];

    for (i, inst) in insts.iter().enumerate().rev() {
        match *inst {
            Inst::Ret(id) => {
                live.insert(id);
                keep[i] = true;
            }
            Inst::Const(dst, _) => {
                if live.remove(&dst) {
                    keep[i] = true;
                }
            }
            Inst::Copy(dst, src) => {
                if live.remove(&dst) {
                    live.insert(src);
                    keep[i] = true;
                }
            }
            Inst::BinOp(dst, op, lhs, rhs) => {
                if live.remove(&dst) || op == BinOp::Div {
                    live.insert(lhs);
                    live.insert(rhs);
                    keep[i] = true;
                }
            }
        }
    }

    insts
        .iter()
        .zip(keep)
        .filter_map(|(inst, k)| if k { Some(inst.clone()) } else { None })
        .collect()
}

/// Evaluates an SSA instruction sequence with optional external parameter bindings.
pub fn eval_ssa(insts: &[Inst], params: &[(ValueId, i64)]) -> Result<i64, SsaError> {
    let mut env: BTreeMap<ValueId, i64> = params.iter().copied().collect();
    for inst in insts {
        match *inst {
            Inst::Const(dst, val) => {
                env.insert(dst, val);
            }
            Inst::Copy(dst, src) => {
                let v = *env.get(&src).ok_or(SsaError::UndefinedValue(src))?;
                env.insert(dst, v);
            }
            Inst::BinOp(dst, op, lhs, rhs) => {
                let a = *env.get(&lhs).ok_or(SsaError::UndefinedValue(lhs))?;
                let b = *env.get(&rhs).ok_or(SsaError::UndefinedValue(rhs))?;
                let res = match op {
                    BinOp::Add => a.wrapping_add(b),
                    BinOp::Sub => a.wrapping_sub(b),
                    BinOp::Mul => a.wrapping_mul(b),
                    BinOp::Div => {
                        if b == 0 {
                            return Err(SsaError::DivisionByZero);
                        }
                        a.wrapping_div(b)
                    }
                };
                env.insert(dst, res);
            }
            Inst::Ret(id) => {
                return env.get(&id).copied().ok_or(SsaError::UndefinedValue(id));
            }
        }
    }
    Err(SsaError::NoReturn)
}
