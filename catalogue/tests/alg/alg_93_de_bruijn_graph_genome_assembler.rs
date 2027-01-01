#[test]
fn kmer_counts_and_graph_spectrum() {
    let seq = "ACGTTGCA";
    let counts = kmer_counts(seq, 3);
    assert_eq!(counts.len(), 6);
    assert_eq!(counts.get("ACG"), Some(&1));
    assert_eq!(counts.get("GCA"), Some(&1));
    assert_eq!(counts.values().sum::<usize>(), seq.len() - 3 + 1);
    let graph = de_bruijn_graph(seq, 3);
    assert_eq!(graph.get("AC"), Some(&vec!["CG".to_string()]));
    assert_eq!(graph.get("CA"), None); // no outgoing edge from terminal node
    assert_eq!(spectrum_edge_count(seq, 3), 6);
}

#[test]
fn assembles_repeat_free_sequence_into_single_contig() {
    let seq = "ACGTTGCATCGAGTC";
    let contigs = assemble_contigs(seq, 4);
    assert_eq!(contigs.len(), 1, "contigs {:?}", contigs);
    assert_eq!(contigs[0], seq);
    assert_eq!(kmer_coverage(&contigs, 4), spectrum_edge_count(seq, 4));
    let short = "ACG";
    assert!(assemble_contigs(short, 4).is_empty());
}

#[test]
fn handles_branches_and_small_cycles_without_panicking() {
    // Repeated 3-mer creates a branch in the graph; all spectrum k-mers are covered.
    let seq = "ATATATGC";
    let contigs = assemble_contigs(seq, 3);
    assert!(!contigs.is_empty());
    assert_eq!(kmer_coverage(&contigs, 3), spectrum_edge_count(seq, 3));
    assert!(contigs.iter().all(|c| c.len() >= 3));
    let graph = de_bruijn_graph(seq, 3);
    assert!(graph.get("AT").unwrap().contains(&"TA".to_string()));
    assert!(graph.get("AT").unwrap().contains(&"TG".to_string()));
    assert!(graph.get("TA").unwrap().contains(&"AT".to_string()));
    let counts = kmer_counts(seq, 2);
    assert_eq!(counts.get("AT"), Some(&3));
}
