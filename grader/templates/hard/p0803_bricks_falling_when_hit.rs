//! 0803. Bricks Falling When Hit (Hard)
//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.
//! Submit this file under `submissions/hard/p0803_bricks_falling_when_hit.rs` and run: python3 grader/grade.py grade --track hard --problem p0803_bricks_falling_when_hit
pub struct Solution;
impl Solution {
    pub fn hit_bricks(mut grid: Vec<Vec<i32>>, hits: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}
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
    fn union(&mut self, a: usize, b: usize) {
        todo!()
    }
    fn component_size(&mut self, x: usize) -> usize {
        todo!()
    }
}
