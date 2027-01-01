//! Principal component analysis and whitening via covariance eigendecomposition.

#[derive(Debug, Clone)]
pub struct Pca {
    pub mean: Vec<f64>,
    pub components: Vec<Vec<f64>>,
    pub explained_variance: Vec<f64>,
}

fn jacobi_symmetric(a: &[Vec<f64>], sweeps: usize) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a.len();
    let mut m = a.to_vec();
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    for _ in 0..sweeps {
        let mut off = 0.0;
        for p in 0..n { for q in p + 1..n { off += m[p][q] * m[p][q]; } }
        if off.sqrt() < 1e-12 { break; }
        for p in 0..n {
            for q in p + 1..n {
                let apq = m[p][q];
                if apq.abs() < 1e-15 { continue; }
                let theta = 0.5 * (2.0 * apq).atan2(m[q][q] - m[p][p]);
                let c = theta.cos();
                let s = theta.sin();
                let app = m[p][p];
                let aqq = m[q][q];
                for k in 0..n {
                    if k != p && k != q {
                        let akp = m[k][p];
                        let akq = m[k][q];
                        m[k][p] = c * akp - s * akq;
                        m[p][k] = m[k][p];
                        m[k][q] = s * akp + c * akq;
                        m[q][k] = m[k][q];
                    }
                }
                m[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq;
                m[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq;
                m[p][q] = 0.0;
                m[q][p] = 0.0;
                for k in 0..n {
                    let vkp = v[k][p];
                    let vkq = v[k][q];
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut pairs: Vec<(f64, usize)> = (0..n).map(|i| (m[i][i], i)).collect();
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let vals = pairs.iter().map(|x| x.0).collect();
    let vecs = pairs.iter().map(|&(_, j)| (0..n).map(|i| v[i][j]).collect()).collect();
    (vals, vecs)
}

impl Pca {
    pub fn fit(x: &[Vec<f64>], n_components: usize) -> Self {
        assert!(!x.is_empty());
        let n = x.len();
        let d = x[0].len();
        let k = n_components.min(d).max(1);
        let mut mean = vec![0.0; d];
        for row in x { for j in 0..d { mean[j] += row[j]; } }
        for m in &mut mean { *m /= n as f64; }
        let mut cov = vec![vec![0.0; d]; d];
        for row in x {
            for i in 0..d {
                let di = row[i] - mean[i];
                for j in 0..=i {
                    cov[i][j] += di * (row[j] - mean[j]);
                }
            }
        }
        let denom = (n.saturating_sub(1)).max(1) as f64;
        for i in 0..d { for j in 0..=i { cov[i][j] /= denom; cov[j][i] = cov[i][j]; } }
        let (values, vectors) = jacobi_symmetric(&cov, 100);
        Self { mean, components: vectors.into_iter().take(k).collect(), explained_variance: values.into_iter().take(k).collect() }
    }
    pub fn transform(&self, row: &[f64]) -> Vec<f64> {
        self.components.iter().map(|comp| {
            comp.iter().zip(row).zip(&self.mean).map(|((w, x), m)| w * (x - m)).sum()
        }).collect()
    }
    pub fn whitened_transform(&self, row: &[f64]) -> Vec<f64> {
        self.transform(row).into_iter().zip(&self.explained_variance)
            .map(|(z, v)| z / v.max(1e-12).sqrt()).collect()
    }
    pub fn inverse_transform(&self, z: &[f64]) -> Vec<f64> {
        let d = self.mean.len();
        let mut out = self.mean.clone();
        for (zi, comp) in z.iter().zip(&self.components) {
            for j in 0..d { out[j] += zi * comp[j]; }
        }
        out
    }
    pub fn explained_variance_ratio(&self, total_variance: f64) -> Vec<f64> {
        self.explained_variance.iter().map(|v| if total_variance > 0.0 { v / total_variance } else { 0.0 }).collect()
    }
}
