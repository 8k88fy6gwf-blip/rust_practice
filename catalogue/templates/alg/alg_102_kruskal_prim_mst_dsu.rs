//! Starter for DSU, Kruskal, and Prim MST.

#[derive(Debug, Clone)]
pub struct Dsu { parent: Vec<usize>, size: Vec<usize>, pub components: usize }
impl Dsu {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn find(&mut self, x: usize) -> usize { todo!() }
    pub fn union(&mut self, a: usize, b: usize) -> bool { todo!() }
    pub fn connected(&mut self, a: usize, b: usize) -> bool { todo!() }
}
pub fn kruskal(n: usize, edges: &[(usize, usize, i64)]) -> Option<(i64, Vec<(usize, usize, i64)>)> { todo!() }
pub fn prim(n: usize, edges: &[(usize, usize, i64)]) -> Option<(i64, Vec<(usize, usize, i64)>)> { todo!() }
