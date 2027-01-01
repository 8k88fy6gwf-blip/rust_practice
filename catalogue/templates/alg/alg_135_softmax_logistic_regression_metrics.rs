//! Starter for logistic/softmax regression and classification metrics.

pub fn sigmoid(z: f64) -> f64 { todo!() }
#[derive(Debug, Clone)]
pub struct LogisticRegression { pub weights: Vec<f64>, pub bias: f64 }
impl LogisticRegression {
    pub fn fit(x: &[Vec<f64>], y: &[usize], lr: f64, epochs: usize, l2: f64) -> Self { todo!() }
    pub fn predict_proba(&self, x: &[f64]) -> f64 { todo!() }
    pub fn predict(&self, x: &[f64]) -> usize { todo!() }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 { todo!() }
}
pub fn softmax(logits: &[f64]) -> Vec<f64> { todo!() }
#[derive(Debug, Clone)]
pub struct SoftmaxRegression { pub weights: Vec<Vec<f64>>, pub biases: Vec<f64>, pub classes: usize }
impl SoftmaxRegression {
    pub fn fit(x: &[Vec<f64>], y: &[usize], classes: usize, lr: f64, epochs: usize, l2: f64) -> Self { todo!() }
    pub fn predict_proba(&self, x: &[f64]) -> Vec<f64> { todo!() }
    pub fn predict(&self, x: &[f64]) -> usize { todo!() }
    pub fn accuracy(&self, x: &[Vec<f64>], y: &[usize]) -> f64 { todo!() }
}
pub fn accuracy(y_true: &[usize], y_pred: &[usize]) -> f64 { todo!() }
pub fn log_loss(y_true: &[usize], probs: &[f64]) -> f64 { todo!() }
pub fn roc_auc(y_true: &[usize], scores: &[f64]) -> f64 { todo!() }
pub fn confusion_matrix(y_true: &[usize], y_pred: &[usize], classes: usize) -> Vec<Vec<usize>> { todo!() }
