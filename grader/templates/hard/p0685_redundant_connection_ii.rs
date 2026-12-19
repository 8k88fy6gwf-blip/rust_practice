//! 685. Redundant Connection II (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0685_redundant_connection_ii.rs` and run: python3 grader/grade.py grade --track hard --problem p0685_redundant_connection_ii
pub struct Solution;
struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}
impl Dsu {
    fn new(n: usize) -> Self {
        todo!()
    }
    fn find(&mut self, mut x: usize) -> usize {
        todo!()
    }
    fn union(&mut self, a: usize, b: usize) -> bool {
        todo!()
    }
}
impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}
