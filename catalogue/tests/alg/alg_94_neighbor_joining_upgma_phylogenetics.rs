fn names() -> Vec<String> { vec!["A".into(), "B".into(), "C".into(), "D".into()] }

fn cherries(tree: &PhyloTree) -> Vec<(String, String)> {
    let mut out = Vec::new();
    fn rec(t: &PhyloTree, out: &mut Vec<(String, String)>) {
        if let PhyloTree::Internal { children } = t {
            if children.len() == 2 {
                if let (PhyloTree::Leaf(a), PhyloTree::Leaf(b)) = (&children[0].1, &children[1].1) {
                    let mut pair = [a.clone(), b.clone()];
                    pair.sort();
                    out.push((pair[0].clone(), pair[1].clone()));
                }
            }
            for (_, c) in children { rec(c, out); }
        }
    }
    rec(tree, &mut out);
    out.sort();
    out
}

#[test]
fn upgma_recovers_ultrametric_clusters() {
    let d = vec![
        vec![0.0, 0.2, 1.0, 1.0],
        vec![0.2, 0.0, 1.0, 1.0],
        vec![1.0, 1.0, 0.0, 0.4],
        vec![1.0, 1.0, 0.4, 0.0],
    ];
    let tree = upgma(&names(), &d);
    let c = cherries(&tree);
    assert_eq!(c, vec![("A".into(), "B".into()), ("C".into(), "D".into())]);
    assert!((tree.total_branch_length() - 1.6).abs() < 1e-9, "sum {}", tree.total_branch_length());
    let nwk = tree.newick();
    assert!(nwk.ends_with(';') && nwk.contains("0.100000") && nwk.contains("0.200000"));
    let mut leaves = tree.leaf_names();
    leaves.sort();
    assert_eq!(leaves, vec!["A", "B", "C", "D"]);
}

#[test]
fn neighbor_joining_recovers_additive_topology_and_branch_sum() {
    // True additive tree: (A:0.1,B:0.2):u --1.2-- v:(C:0.3,D:0.15)
    let d = vec![
        vec![0.0, 0.3, 1.6, 1.45],
        vec![0.3, 0.0, 1.7, 1.55],
        vec![1.6, 1.7, 0.0, 0.45],
        vec![1.45, 1.55, 0.45, 0.0],
    ];
    let tree = neighbor_joining(&names(), &d);
    assert_eq!(cherries(&tree), vec![("A".into(), "B".into()), ("C".into(), "D".into())]);
    let expected = 0.1 + 0.2 + 0.3 + 0.15 + 1.2;
    assert!((tree.total_branch_length() - expected).abs() < 1e-8, "sum {} expected {expected}", tree.total_branch_length());
    assert!(tree.newick().ends_with(';'));
    let single = neighbor_joining(&["X".to_string()], &[vec![0.0]]);
    assert_eq!(single.newick(), "X;");
    let two = upgma(&["A".into(), "B".into()], &[vec![0.0, 0.8], vec![0.8, 0.0]]);
    assert!((two.total_branch_length() - 0.8).abs() < 1e-12);
}

#[test]
fn upgma_average_linkage_updates_weighted_distances() {
    let d = vec![
        vec![0.0, 0.2, 1.0, 1.2],
        vec![0.2, 0.0, 1.0, 1.2],
        vec![1.0, 1.0, 0.0, 0.6],
        vec![1.2, 1.2, 0.6, 0.0],
    ];
    let tree = upgma(&names(), &d);
    assert_eq!(cherries(&tree), vec![("A".into(), "B".into()), ("C".into(), "D".into())]);
    // Root join distance average between {A,B} and {C,D} = (1+1.2+1+1.2)/4 = 1.1 => branches .55 each
    assert!((tree.total_branch_length() - (0.1 + 0.1 + 0.3 + 0.3 + 0.55 + 0.55)).abs() < 1e-9);
}
