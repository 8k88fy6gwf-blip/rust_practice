//! Starter for CART decision trees and random forests.

#[derive(Debug, Clone)]
pub enum TreeNode { Leaf { class: usize }, Split { feature: usize, threshold: f64, left: Box<TreeNode>, right: Box<TreeNode> } }
#[derive(Debug, Clone)]
pub struct DecisionTree { pub root: TreeNode, pub features: Vec<usize> }
impl DecisionTree {
    pub fn fit(x: &[Vec<f64>], y: &[usize], max_depth: usize, min_leaf: usize) -> Self { todo!() }
    pub fn fit_with_features(x: &[Vec<f64>], y: &[usize], max_depth: usize, min_leaf: usize, features: &[usize]) -> Self { todo!() }
    pub fn predict(&self, point: &[f64]) -> usize { todo!() }
    pub fn depth(&self) -> usize { todo!() }
}
#[derive(Debug, Clone)]
pub struct RandomForest { pub trees: Vec<DecisionTree>, pub classes: usize }
impl RandomForest {
    pub fn fit(x: &[Vec<f64>], y: &[usize], n_trees: usize, max_depth: usize, seed: u64) -> Self { todo!() }
    pub fn predict(&self, point: &[f64]) -> usize { todo!() }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 { todo!() }
}
