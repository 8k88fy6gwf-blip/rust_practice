//! Starter for Heavy-Light Decomposition and a Link-Cut Tree.

#[derive(Debug, Clone)]
pub struct Hld {
    n: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    size: Vec<usize>,
    heavy: Vec<Option<usize>>,
    head: Vec<usize>,
    pos: Vec<usize>,
    base: Vec<i64>,
}

impl Hld {
    pub fn new(n: usize, root: usize, edges: &[(usize, usize)], values: &[i64]) -> Self { todo!() }
    pub fn parent(&self, v: usize) -> usize { todo!() }
    pub fn depth(&self, v: usize) -> usize { todo!() }
    pub fn subtree_size(&self, v: usize) -> usize { todo!() }
    pub fn position(&self, v: usize) -> usize { todo!() }
    pub fn head(&self, v: usize) -> usize { todo!() }
    pub fn lca(&self, a: usize, b: usize) -> usize { todo!() }
    pub fn path_sum(&self, u: usize, v: usize) -> i64 { todo!() }
    pub fn path_max(&self, u: usize, v: usize) -> i64 { todo!() }
    pub fn n(&self) -> usize { todo!() }
}

#[derive(Debug, Clone)]
pub struct LinkCutTree {
    ch: Vec<[usize; 2]>,
    parent: Vec<usize>,
    rev: Vec<bool>,
    val: Vec<i64>,
    sum: Vec<i64>,
}

impl LinkCutTree {
    pub fn new(values: &[i64]) -> Self { todo!() }
    pub fn make_root(&mut self, x: usize) { todo!() }
    pub fn find_root(&mut self, x: usize) -> usize { todo!() }
    pub fn connected(&mut self, u: usize, v: usize) -> bool { todo!() }
    pub fn link(&mut self, u: usize, v: usize) { todo!() }
    pub fn cut(&mut self, u: usize, v: usize) { todo!() }
    pub fn path_sum(&mut self, u: usize, v: usize) -> Option<i64> { todo!() }
    pub fn set_value(&mut self, x: usize, v: i64) { todo!() }
}
