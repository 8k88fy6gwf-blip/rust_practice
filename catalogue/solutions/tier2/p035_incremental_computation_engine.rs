//! Project 35: Incremental Computation Engine (Salsa-Style)

use std::collections::HashMap;
use std::rc::Rc;

pub type QueryFn = Rc<dyn Fn(&mut QueryCtx<'_>) -> i64>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Dep {
    Input(String),
    Query(String),
}

struct MemoEntry {
    value: i64,
    verified_at: u64,
    changed_at: u64,
    deps: Vec<Dep>,
}

#[derive(Default)]
pub struct Engine {
    revision: u64,
    inputs: HashMap<String, (i64, u64)>,
    queries: HashMap<String, QueryFn>,
    memos: HashMap<String, MemoEntry>,
    recomputes: HashMap<String, usize>,
}

pub struct QueryCtx<'a> {
    engine: &'a mut Engine,
    deps: Vec<Dep>,
}

impl<'a> QueryCtx<'a> {
    pub fn input(&mut self, name: &str) -> i64 {
        self.deps.push(Dep::Input(name.to_string()));
        self.engine.get_input(name).unwrap_or(0)
    }

    pub fn query(&mut self, name: &str) -> i64 {
        self.deps.push(Dep::Query(name.to_string()));
        self.engine.query(name)
    }
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn set_input(&mut self, name: &str, value: i64) {
        if let Some((old, _)) = self.inputs.get(name) {
            if *old == value {
                return;
            }
        }
        self.revision += 1;
        self.inputs.insert(name.to_string(), (value, self.revision));
    }

    pub fn get_input(&self, name: &str) -> Option<i64> {
        self.inputs.get(name).map(|&(v, _)| v)
    }

    pub fn define_query(&mut self, name: &str, f: impl Fn(&mut QueryCtx<'_>) -> i64 + 'static) {
        self.queries.insert(name.to_string(), Rc::new(f));
    }

    pub fn query(&mut self, name: &str) -> i64 {
        let rev = self.revision;
        if let Some((verified_at, deps)) = self
            .memos
            .get(name)
            .map(|m| (m.verified_at, m.deps.clone()))
        {
            if verified_at == rev {
                return self.memos[name].value;
            }
            let mut dirty = false;
            for dep in &deps {
                match dep {
                    Dep::Input(k) => {
                        let changed_at = self.inputs.get(k).map_or(0, |&(_, c)| c);
                        if changed_at > verified_at {
                            dirty = true;
                            break;
                        }
                    }
                    Dep::Query(q) => {
                        let _ = self.query(q);
                        let changed_at = self.memos.get(q).map_or(0, |m| m.changed_at);
                        if changed_at > verified_at {
                            dirty = true;
                            break;
                        }
                    }
                }
            }
            if !dirty {
                if let Some(m) = self.memos.get_mut(name) {
                    m.verified_at = rev;
                    return m.value;
                }
            }
        }

        let func = self
            .queries
            .get(name)
            .cloned()
            .unwrap_or_else(|| panic!("unknown query `{name}`"));
        let mut ctx = QueryCtx {
            engine: self,
            deps: Vec::new(),
        };
        let value = func(&mut ctx);
        let deps = ctx.deps;

        *self.recomputes.entry(name.to_string()).or_insert(0) += 1;
        let changed_at = match self.memos.get(name) {
            Some(prev) if prev.value == value => prev.changed_at,
            _ => rev,
        };
        self.memos.insert(
            name.to_string(),
            MemoEntry {
                value,
                verified_at: rev,
                changed_at,
                deps,
            },
        );
        value
    }

    pub fn recompute_count(&self, name: &str) -> usize {
        self.recomputes.get(name).copied().unwrap_or(0)
    }
}
