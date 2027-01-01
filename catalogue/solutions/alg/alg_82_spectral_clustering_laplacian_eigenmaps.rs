//! Spectral clustering and Laplacian eigenmaps: RBF affinity graph,
//! symmetric normalized Laplacian, Jacobi eigensolver and deterministic k-means.

fn dist_sq(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum() }

pub fn rbf_affinity(points: &[Vec<f64>], gamma: f64) -> Vec<Vec<f64>> {
    let n = points.len();
    let mut w = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in i + 1..n {
            let v = (-gamma * dist_sq(&points[i], &points[j])).exp();
            w[i][j] = v;
            w[j][i] = v;
        }
    }
    w
}

pub fn knn_affinity(points: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    let n = points.len();
    let mut w = vec![vec![0.0; n]; n];
    for i in 0..n {
        let mut neighbors: Vec<(f64, usize)> = (0..n).filter(|&j| j != i)
            .map(|j| (dist_sq(&points[i], &points[j]), j)).collect();
        neighbors.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
        for &(_, j) in neighbors.iter().take(k.min(n.saturating_sub(1))) {
            w[i][j] = 1.0;
            w[j][i] = 1.0;
        }
    }
    w
}

pub fn normalized_laplacian(w: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = w.len();
    let deg: Vec<f64> = (0..n).map(|i| w[i].iter().sum()).collect();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        if deg[i] <= 1e-15 { l[i][i] = 1.0; continue; }
        l[i][i] = 1.0;
        for j in 0..n {
            if i != j && w[i][j] != 0.0 && deg[j] > 1e-15 {
                l[i][j] = -w[i][j] / (deg[i] * deg[j]).sqrt();
            }
        }
    }
    l
}

fn eigen_symmetric(a: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a.len();
    let mut m = a.to_vec();
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    for _ in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in p + 1..n { off += m[p][q] * m[p][q]; } }
        if off.sqrt() < 1e-11 { break; }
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
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let values: Vec<f64> = pairs.iter().map(|x| x.0).collect();
    let vectors: Vec<Vec<f64>> = pairs.iter().map(|&(_, idx)| (0..n).map(|r| v[r][idx]).collect()).collect();
    (values, vectors)
}

pub fn spectral_embedding(affinity: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    let n = affinity.len();
    let lap = normalized_laplacian(affinity);
    let (_, vectors) = eigen_symmetric(&lap);
    let k = k.min(n);
    (0..n).map(|i| {
        let row: Vec<f64> = (0..k).map(|d| vectors[d][i]).collect();
        let norm = row.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm > 1e-12 { row.iter().map(|x| x / norm).collect() } else { row }
    }).collect()
}

fn d2(a: &[f64], b: &[f64]) -> f64 { dist_sq(a, b) }

pub fn kmeans(data: &[Vec<f64>], k: usize, seed: u64, iters: usize) -> Vec<usize> {
    let n = data.len();
    if n == 0 { return Vec::new(); }
    let k = k.min(n).max(1);
    let mut centers: Vec<Vec<f64>> = Vec::with_capacity(k);
    centers.push(data[(seed as usize) % n].clone());
    while centers.len() < k {
        let mut best_idx = 0;
        let mut best_d = -1.0;
        for (i, p) in data.iter().enumerate() {
            let dmin = centers.iter().map(|c| d2(p, c)).fold(f64::INFINITY, f64::min);
            if dmin > best_d { best_d = dmin; best_idx = i; }
        }
        centers.push(data[best_idx].clone());
    }
    let mut labels = vec![0usize; n];
    for _ in 0..iters.max(1) {
        let mut changed = false;
        for (i, p) in data.iter().enumerate() {
            let mut best = 0;
            let mut bd = f64::INFINITY;
            for (c, center) in centers.iter().enumerate() {
                let d = d2(p, center);
                if d < bd { bd = d; best = c; }
            }
            if labels[i] != best { labels[i] = best; changed = true; }
        }
        let dim = data[0].len();
        let mut sums = vec![vec![0.0; dim]; k];
        let mut counts = vec![0usize; k];
        for (i, p) in data.iter().enumerate() {
            counts[labels[i]] += 1;
            for d in 0..dim { sums[labels[i]][d] += p[d]; }
        }
        for c in 0..k {
            if counts[c] > 0 {
                for d in 0..dim { centers[c][d] = sums[c][d] / counts[c] as f64; }
            }
        }
        if !changed { break; }
    }
    labels
}

pub fn spectral_clustering(points: &[Vec<f64>], k: usize, gamma: f64, seed: u64) -> Vec<usize> {
    let w = rbf_affinity(points, gamma);
    let emb = spectral_embedding(&w, k);
    kmeans(&emb, k, seed, 100)
}
