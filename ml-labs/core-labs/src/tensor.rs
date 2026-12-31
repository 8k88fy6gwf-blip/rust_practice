//! Dense row-major `f32` matrix with the kernels used by attention and MLP labs.

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f32>,
}

impl Matrix {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn from_vec(data: Vec<f32>, rows: usize, cols: usize) -> Self {
        assert_eq!(data.len(), rows * cols, "data length must equal rows*cols");
        Self { rows, cols, data }
    }

    pub fn from_fn(rows: usize, cols: usize, mut f: impl FnMut(usize, usize) -> f32) -> Self {
        let mut data = Vec::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                data.push(f(r, c));
            }
        }
        Self { rows, cols, data }
    }

    pub fn get(&self, r: usize, c: usize) -> f32 {
        self.data[r * self.cols + c]
    }

    pub fn set(&mut self, r: usize, c: usize, value: f32) {
        self.data[r * self.cols + c] = value;
    }

    pub fn row(&self, r: usize) -> &[f32] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn transpose(&self) -> Self {
        Self::from_fn(self.cols, self.rows, |r, c| self.get(c, r))
    }

    /// Schoolbook GEMM in i-k-j order so the inner loop is contiguous in `B` and `C`.
    pub fn matmul(&self, other: &Self) -> Self {
        assert_eq!(self.cols, other.rows, "inner dimensions must match");
        let mut out = Self::zeros(self.rows, other.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.get(i, k);
                if a == 0.0 {
                    continue;
                }
                let b_row = k * other.cols;
                let c_row = i * out.cols;
                for j in 0..other.cols {
                    out.data[c_row + j] += a * other.data[b_row + j];
                }
            }
        }
        out
    }

    /// Matmul with square tiles to improve cache reuse. Results match [`Self::matmul`].
    pub fn matmul_tiled(&self, other: &Self, tile: usize) -> Self {
        assert_eq!(self.cols, other.rows, "inner dimensions must match");
        let tile = tile.max(1);
        let mut out = Self::zeros(self.rows, other.cols);
        for ii in (0..self.rows).step_by(tile) {
            for kk in (0..self.cols).step_by(tile) {
                for jj in (0..other.cols).step_by(tile) {
                    let i_end = (ii + tile).min(self.rows);
                    let k_end = (kk + tile).min(self.cols);
                    let j_end = (jj + tile).min(other.cols);
                    for i in ii..i_end {
                        for k in kk..k_end {
                            let a = self.get(i, k);
                            for j in jj..j_end {
                                out.data[i * out.cols + j] += a * other.get(k, j);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub fn add_bias(&self, bias: &[f32]) -> Self {
        assert_eq!(bias.len(), self.cols);
        let mut out = self.clone();
        for r in 0..self.rows {
            for c in 0..self.cols {
                out.data[r * self.cols + c] += bias[c];
            }
        }
        out
    }

    /// Numerically stable row-wise softmax.
    pub fn softmax_rows(&self) -> Self {
        let mut out = self.clone();
        for r in 0..self.rows {
            let start = r * self.cols;
            let row = &mut out.data[start..start + self.cols];
            softmax_in_place(row);
        }
        out
    }

    pub fn map(&self, f: impl Fn(f32) -> f32) -> Self {
        Self {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(|&x| f(x)).collect(),
        }
    }

    /// LayerNorm over each row with optional affine weight/bias.
    pub fn layer_norm_rows(&self, weight: &[f32], bias: &[f32], eps: f32) -> Self {
        assert_eq!(weight.len(), self.cols);
        assert_eq!(bias.len(), self.cols);
        let mut out = self.clone();
        for r in 0..self.rows {
            let start = r * self.cols;
            let row = &self.data[start..start + self.cols];
            let mean = row.iter().sum::<f32>() / self.cols as f32;
            let var = row.iter().map(|&x| (x - mean) * (x - mean)).sum::<f32>() / self.cols as f32;
            let inv = 1.0 / (var + eps).sqrt();
            for c in 0..self.cols {
                out.data[start + c] = (row[c] - mean) * inv * weight[c] + bias[c];
            }
        }
        out
    }
}

pub fn softmax_in_place(row: &mut [f32]) {
    if row.is_empty() {
        return;
    }
    let max = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    for v in row.iter_mut() {
        *v = (*v - max).exp();
        sum += *v;
    }
    if sum > 0.0 {
        for v in row.iter_mut() {
            *v /= sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matmul_matches_tiled() {
        let a = Matrix::from_fn(5, 7, |r, c| (r as f32) * 0.5 - c as f32 * 0.25);
        let b = Matrix::from_fn(7, 4, |r, c| ((r + c) as f32).sin());
        let naive = a.matmul(&b);
        let tiled = a.matmul_tiled(&b, 2);
        for (x, y) in naive.data.iter().zip(&tiled.data) {
            assert!((x - y).abs() < 1e-5, "{x} vs {y}");
        }
    }

    #[test]
    fn softmax_rows_are_stable_and_sum_to_one() {
        let m = Matrix::from_vec(vec![1000.0, 1000.0, 0.0, 1.0, 2.0, 3.0], 2, 3);
        let s = m.softmax_rows();
        for r in 0..2 {
            let sum: f32 = s.row(r).iter().sum();
            assert!((sum - 1.0).abs() < 1e-6);
        }
        assert!((s.get(0, 0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn layer_norm_centers_rows() {
        let m = Matrix::from_vec(vec![1.0, 2.0, 3.0, 4.0], 2, 2);
        let out = m.layer_norm_rows(&[1.0, 1.0], &[0.0, 0.0], 1e-5);
        for r in 0..2 {
            let sum: f32 = out.row(r).iter().sum();
            assert!(sum.abs() < 1e-5);
        }
        assert!((out.get(0, 0) + out.get(0, 1)).abs() < 1e-6);
    }
}
