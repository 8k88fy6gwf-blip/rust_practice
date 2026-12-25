//! Project 43: Columnar Query Engine & SIMD Vectorized Analytics

#[repr(align(64))]
struct AlignedLanes([f64; 8]);

#[derive(Debug, Clone)]
pub struct ColumnBatch {
    pub keys: Vec<i64>,
    pub values: Vec<f64>,
}

impl ColumnBatch {
    pub fn new(keys: Vec<i64>, values: Vec<f64>) -> Self {
        assert_eq!(keys.len(), values.len(), "column lengths must match");
        Self { keys, values }
    }
}

/// Builds a selection mask where `mask[i] == (col[i] > threshold)`.
pub fn filter_gt_mask(col: &[i64], threshold: i64) -> Vec<bool> {
    col.iter().map(|&v| v > threshold).collect()
}

/// Sums `values[i]` where `mask[i]` is true using fixed-width lane accumulators.
pub fn masked_sum(values: &[f64], mask: &[bool]) -> f64 {
    assert_eq!(values.len(), mask.len(), "value and mask lengths must match");
    let mut lanes = AlignedLanes([0.0; 8]);
    let mut v_chunks = values.chunks_exact(8);
    let mut m_chunks = mask.chunks_exact(8);
    for (vc, mc) in v_chunks.by_ref().zip(m_chunks.by_ref()) {
        for i in 0..8 {
            let select = mc[i] as u8 as f64;
            lanes.0[i] += vc[i] * select;
        }
    }
    let mut total: f64 = lanes.0.iter().sum();
    for (&v, &m) in v_chunks.remainder().iter().zip(m_chunks.remainder().iter()) {
        total += v * (m as u8 as f64);
    }
    total
}

/// Filters `batch.keys > threshold` and returns `(matching_count, sum_of_values)`.
pub fn filter_and_sum(batch: &ColumnBatch, threshold: i64) -> (usize, f64) {
    let mask = filter_gt_mask(&batch.keys, threshold);
    let count = mask.iter().map(|&m| m as usize).sum();
    let sum = masked_sum(&batch.values, &mask);
    (count, sum)
}

/// Aggregates `values` into `num_groups` buckets indexed by `keys[i]`.
pub fn group_sum_bounded(keys: &[u32], values: &[f64], num_groups: usize) -> Vec<f64> {
    assert_eq!(keys.len(), values.len(), "key and value lengths must match");
    let mut sums = vec![0.0_f64; num_groups];
    for (&k, &v) in keys.iter().zip(values.iter()) {
        sums[k as usize] += v;
    }
    sums
}
