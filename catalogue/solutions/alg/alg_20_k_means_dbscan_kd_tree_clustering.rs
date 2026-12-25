//! ALG-20: K-Means++ Initialization & Lloyd Clustering — Reference Solution.

#[derive(Debug, Clone, PartialEq)]
pub struct KMeansResult {
    pub centroids: Vec<Vec<f64>>,
    pub labels: Vec<usize>,
    pub inertia: f64,
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

fn sq_dist(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| (x - y) * (x - y)).sum()
}

pub fn kmeans_plus_plus_init(points: &[Vec<f64>], k: usize, seed: u64) -> Vec<Vec<f64>> {
    assert!(!points.is_empty() && k > 0 && k <= points.len());
    let mut rng = Rng::new(seed);
    let mut centroids = Vec::with_capacity(k);

    let first = (rng.next_u64() as usize) % points.len();
    centroids.push(points[first].clone());

    let mut min_dists = vec![f64::INFINITY; points.len()];
    while centroids.len() < k {
        let last = centroids.last().unwrap();
        let mut total = 0.0;
        for (p, d) in points.iter().zip(min_dists.iter_mut()) {
            *d = (*d).min(sq_dist(p, last));
            total += *d;
        }

        if total == 0.0 {
            let idx = (rng.next_u64() as usize) % points.len();
            centroids.push(points[idx].clone());
            continue;
        }

        let target = rng.next_f64() * total;
        let mut cumulative = 0.0;
        let mut chosen = points.len() - 1;
        for (i, &d) in min_dists.iter().enumerate() {
            cumulative += d;
            if cumulative >= target {
                chosen = i;
                break;
            }
        }
        centroids.push(points[chosen].clone());
    }

    centroids
}

pub fn kmeans(points: &[Vec<f64>], k: usize, max_iter: usize, seed: u64) -> KMeansResult {
    assert!(!points.is_empty() && k > 0 && k <= points.len());
    let dim = points[0].len();
    let mut centroids = kmeans_plus_plus_init(points, k, seed);
    let mut labels = vec![0usize; points.len()];
    let mut inertia = 0.0;

    for _ in 0..max_iter {
        let mut changed = false;
        inertia = 0.0;

        for (i, p) in points.iter().enumerate() {
            let mut best_c = 0usize;
            let mut best_d = f64::INFINITY;
            for (ci, c) in centroids.iter().enumerate() {
                let d = sq_dist(p, c);
                if d < best_d {
                    best_d = d;
                    best_c = ci;
                }
            }
            if labels[i] != best_c {
                labels[i] = best_c;
                changed = true;
            }
            inertia += best_d;
        }

        let mut sums = vec![vec![0.0; dim]; k];
        let mut counts = vec![0usize; k];
        for (p, &label) in points.iter().zip(labels.iter()) {
            counts[label] += 1;
            for (s, &x) in sums[label].iter_mut().zip(p.iter()) {
                *s += x;
            }
        }

        for (ci, c) in centroids.iter_mut().enumerate() {
            if counts[ci] > 0 {
                let inv = 1.0 / (counts[ci] as f64);
                for (dest, &s) in c.iter_mut().zip(sums[ci].iter()) {
                    *dest = s * inv;
                }
            }
        }

        if !changed {
            break;
        }
    }

    KMeansResult {
        centroids,
        labels,
        inertia,
    }
}
