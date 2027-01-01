#[test]
fn kruskal_and_prim_agree_on_weight() {
    let edges = vec![(0,1,4),(0,2,3),(1,2,1),(1,3,2),(2,3,4),(3,4,2),(2,4,5)];
    let (wk, ek) = kruskal(5, &edges).unwrap();
    let (wp, ep) = prim(5, &edges).unwrap();
    assert_eq!(wk, 8);
    assert_eq!(wp, 8);
    assert_eq!(ek.len(), 4);
    assert_eq!(ep.len(), 4);
    let total: i64 = ek.iter().map(|e| e.2).sum();
    assert_eq!(total, 8);
}

#[test]
fn dsu_properties_and_disconnected_graph() {
    let mut dsu = Dsu::new(5);
    assert!(dsu.union(0, 1));
    assert!(!dsu.union(1, 0));
    assert!(dsu.connected(0, 1));
    assert_eq!(dsu.components, 4);
    assert_eq!(dsu.find(1), dsu.find(0));
    let disconnected = vec![(0,1,1),(2,3,1)];
    assert!(kruskal(4, &disconnected).is_none());
    assert!(prim(4, &disconnected).is_none());
}

#[test]
fn empty_single_node_and_negative_weights() {
    assert_eq!(kruskal(0, &[]), Some((0, vec![])));
    assert_eq!(prim(1, &[]), Some((0, vec![])));
    let edges = vec![(0,1,-5),(1,2,-2),(0,2,10)];
    assert_eq!(kruskal(3, &edges).unwrap().0, -7);
    assert_eq!(prim(3, &edges).unwrap().0, -7);
}
