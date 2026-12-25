#[test]
fn dsu_operations() {
    let mut dsu = Dsu::new(6);
    assert_eq!(dsu.components(), 6);
    assert!(dsu.union(0, 1));
    assert!(dsu.union(1, 2));
    assert!(!dsu.union(0, 2));
    assert!(dsu.same_set(0, 2));
    assert!(!dsu.same_set(0, 3));
    assert_eq!(dsu.component_size(1), 3);
    assert_eq!(dsu.components(), 4);
    assert!(dsu.union(3, 4));
    assert!(dsu.union(2, 4));
    assert_eq!(dsu.component_size(0), 5);
    assert_eq!(dsu.components(), 2);
}

#[test]
fn kruskal_mst_connected() {
    let edges = [
        Edge { u: 0, v: 1, w: 4 },
        Edge { u: 0, v: 2, w: 3 },
        Edge { u: 1, v: 2, w: 1 },
        Edge { u: 1, v: 3, w: 2 },
        Edge { u: 2, v: 3, w: 4 },
        Edge { u: 3, v: 4, w: 2 },
        Edge { u: 4, v: 5, w: 6 },
    ];
    let (weight, chosen) = kruskal_mst(6, &edges).expect("connected graph");
    assert_eq!(weight, 14);
    assert_eq!(chosen.len(), 5);
}

#[test]
fn kruskal_mst_disconnected_and_trivial() {
    assert_eq!(kruskal_mst(3, &[Edge { u: 0, v: 1, w: 1 }]), None);
    assert_eq!(kruskal_mst(1, &[]), Some((0, vec![])));
    assert_eq!(kruskal_mst(0, &[]), Some((0, vec![])));
}
