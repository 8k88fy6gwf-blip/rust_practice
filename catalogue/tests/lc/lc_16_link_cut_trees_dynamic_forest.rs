#[test]
fn lct_basic_link_cut_and_path_sum() {
    let mut lct = LinkCutTree::new(&[10, 20, 30, 40, 50]);
    assert!(!lct.connected(0, 4));
    assert!(lct.link(0, 1));
    assert!(lct.link(1, 2));
    assert!(lct.link(2, 3));
    assert!(lct.link(3, 4));
    assert!(!lct.link(0, 4)); // would create a cycle
    assert_eq!(lct.path_sum(0, 4), Some(150));
    assert_eq!(lct.path_sum(1, 3), Some(90));

    lct.set_value(2, 100);
    assert_eq!(lct.path_sum(0, 4), Some(220));

    assert!(lct.cut(2, 3));
    assert!(!lct.cut(2, 3));
    assert!(!lct.connected(0, 4));
    assert_eq!(lct.path_sum(0, 2), Some(130));
    assert_eq!(lct.path_sum(3, 4), Some(90));
    assert_eq!(lct.path_sum(0, 4), None);
}

#[test]
fn lct_matches_naive_oracle_randomized() {
    use std::collections::{HashSet, VecDeque};

    fn oracle_path_sum(adj: &[HashSet<usize>], vals: &[i64], u: usize, v: usize) -> Option<i64> {
        let n = adj.len();
        let mut parent = vec![usize::MAX; n];
        let mut q = VecDeque::new();
        q.push_back(u);
        parent[u] = u;
        while let Some(cur) = q.pop_front() {
            if cur == v {
                let mut sum = 0i64;
                let mut x = v;
                loop {
                    sum += vals[x];
                    if x == u {
                        break;
                    }
                    x = parent[x];
                }
                return Some(sum);
            }
            for &nxt in &adj[cur] {
                if parent[nxt] == usize::MAX {
                    parent[nxt] = cur;
                    q.push_back(nxt);
                }
            }
        }
        None
    }

    let n = 16usize;
    let mut vals: Vec<i64> = (1..=n as i64).collect();
    let mut lct = LinkCutTree::new(&vals);
    let mut adj: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next_u64 = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    for _ in 0..800 {
        let op = next_u64() % 4;
        let u = (next_u64() as usize) % n;
        let v = (next_u64() as usize) % n;
        match op {
            0 => {
                let expected = u != v && oracle_path_sum(&adj, &vals, u, v).is_none();
                assert_eq!(lct.link(u, v), expected);
                if expected {
                    adj[u].insert(v);
                    adj[v].insert(u);
                }
            }
            1 => {
                let expected = adj[u].remove(&v);
                if expected {
                    adj[v].remove(&u);
                }
                assert_eq!(lct.cut(u, v), expected);
            }
            2 => {
                let new_val = (next_u64() % 200) as i64 - 100;
                vals[u] = new_val;
                lct.set_value(u, new_val);
            }
            _ => {
                assert_eq!(lct.path_sum(u, v), oracle_path_sum(&adj, &vals, u, v));
            }
        }
    }
}

#[test]
fn lct_single_vertex_and_self_loops() {
    let mut lct = LinkCutTree::new(&[42]);
    assert!(lct.connected(0, 0));
    assert!(!lct.link(0, 0));
    assert!(!lct.cut(0, 0));
    assert_eq!(lct.path_sum(0, 0), Some(42));
    lct.set_value(0, -7);
    assert_eq!(lct.path_sum(0, 0), Some(-7));
}
