#[derive(Clone, Debug, PartialEq, Eq)]
struct MinVal(i64);

impl Monoid for MinVal {
    fn identity() -> Self {
        Self(i64::MAX)
    }
    fn combine(&self, other: &Self) -> Self {
        Self(self.0.min(other.0))
    }
}

#[test]
fn fenwick_tree_point_update_and_range_sum() {
    let mut ft = FenwickTree::from_slice(&[3, 2, -1, 6, 5, 4, -3, 3, 7, 2, 3]);
    assert_eq!(ft.prefix_sum(4), 15);
    assert_eq!(ft.range_sum(2, 6), 11);
    ft.add(3, 4);
    assert_eq!(ft.range_sum(2, 6), 15);
    assert_eq!(ft.range_sum(5, 2), 0);
}

#[test]
fn generic_monoid_segtree_min_queries() {
    let vals: Vec<MinVal> = [5, 3, 8, 1, 6, 2, 7].into_iter().map(MinVal).collect();
    let mut st = SegTree::from_slice(&vals);
    assert_eq!(st.query(0, 2), MinVal(3));
    assert_eq!(st.query(0, 6), MinVal(1));
    st.set(3, MinVal(10));
    assert_eq!(st.query(0, 6), MinVal(2));
}

#[test]
fn lazy_segtree_matches_naive_oracle() {
    let mut arr = vec![1i64, -2, 3, 4, -5, 6, 7, -8, 9, 0];
    let mut lst = LazySegTree::from_slice(&arr);
    let updates = [(0, 4, 3), (2, 8, -2), (5, 9, 10), (3, 3, -7)];
    for (l, r, d) in updates {
        lst.range_add(l, r, d);
        for v in &mut arr[l..=r] {
            *v += d;
        }
        for i in 0..arr.len() {
            for j in i..arr.len() {
                let expected: i64 = arr[i..=j].iter().sum();
                assert_eq!(lst.range_sum(i, j), expected);
            }
        }
    }
}
