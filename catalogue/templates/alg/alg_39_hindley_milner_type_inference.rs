//! ALG-39: Hindley-Milner Type Inference (Algorithm W).
//!
//! Pure-`std` Hindley-Milner type unification with union-find type variables
//! and occurs-check cycle prevention.

/// Simple ML-style monotype representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Var(usize),
    Int,
    Bool,
    Arrow(Box<Type>, Box<Type>),
}

/// Errors produced during Hindley-Milner unification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnifyError {
    Mismatch(Type, Type),
    OccursCheck(usize, Type),
}

/// Union-find substitution table managing type variables and unification.
#[derive(Debug, Default, Clone)]
pub struct Unifier {
    parents: Vec<Option<Type>>,
}

impl Unifier {
    pub fn new() -> Self {
        Self {
            parents: Vec::new(),
        }
    }

    /// Allocate a fresh unbound type variable.
    pub fn fresh_var(&mut self) -> Type {
        todo!()
    }

    /// Follow bound type variable links and return the shallow representative.
    pub fn find(&mut self, ty: &Type) -> Type {
        let _ = ty;
        todo!()
    }

    /// Recursively resolve all bound type variables inside `ty`.
    pub fn resolve(&mut self, ty: &Type) -> Type {
        let _ = ty;
        todo!()
    }

    /// Unify `a` and `b`, enforcing the occurs check to forbid infinite types.
    pub fn unify(&mut self, a: &Type, b: &Type) -> Result<(), UnifyError> {
        let _ = (a, b);
        todo!()
    }
}
