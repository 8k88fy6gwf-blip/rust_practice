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
        let id = self.parents.len();
        self.parents.push(None);
        Type::Var(id)
    }

    /// Follow bound type variable links and return the shallow representative.
    pub fn find(&mut self, ty: &Type) -> Type {
        match ty {
            Type::Var(id) => {
                if let Some(bound) = self.parents[*id].clone() {
                    let root = self.find(&bound);
                    self.parents[*id] = Some(root.clone());
                    root
                } else {
                    Type::Var(*id)
                }
            }
            other => other.clone(),
        }
    }

    /// Recursively resolve all bound type variables inside `ty`.
    pub fn resolve(&mut self, ty: &Type) -> Type {
        match self.find(ty) {
            Type::Arrow(a, b) => Type::Arrow(Box::new(self.resolve(&a)), Box::new(self.resolve(&b))),
            other => other,
        }
    }

    fn occurs(&mut self, var: usize, ty: &Type) -> bool {
        match self.find(ty) {
            Type::Var(id) => id == var,
            Type::Arrow(a, b) => self.occurs(var, &a) || self.occurs(var, &b),
            Type::Int | Type::Bool => false,
        }
    }

    /// Unify `a` and `b`, enforcing the occurs check to forbid infinite types.
    pub fn unify(&mut self, a: &Type, b: &Type) -> Result<(), UnifyError> {
        let ra = self.find(a);
        let rb = self.find(b);
        match (ra, rb) {
            (Type::Var(x), Type::Var(y)) if x == y => Ok(()),
            (Type::Var(x), other) => {
                if self.occurs(x, &other) {
                    Err(UnifyError::OccursCheck(x, other))
                } else {
                    self.parents[x] = Some(other);
                    Ok(())
                }
            }
            (other, Type::Var(y)) => {
                if self.occurs(y, &other) {
                    Err(UnifyError::OccursCheck(y, other))
                } else {
                    self.parents[y] = Some(other);
                    Ok(())
                }
            }
            (Type::Int, Type::Int) | (Type::Bool, Type::Bool) => Ok(()),
            (Type::Arrow(a1, a2), Type::Arrow(b1, b2)) => {
                self.unify(&a1, &b1)?;
                self.unify(&a2, &b2)
            }
            (l, r) => Err(UnifyError::Mismatch(l, r)),
        }
    }
}
