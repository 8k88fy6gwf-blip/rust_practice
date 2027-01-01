#[test]
fn learns_context_similarity_on_tiny_corpus() {
    // Words 0 and 4 share contexts 2,3 in repeated two-sentence corpus.
    // Word 8 only co-occurs with 9,10.
    let mut sentences = Vec::new();
    for _ in 0..15 {
        sentences.push(vec![0, 2, 3, 4]);
        sentences.push(vec![4, 2, 3, 0]);
        sentences.push(vec![8, 9, 10]);
    }
    let w2v = Word2Vec::train(&sentences, 11, 6, 2, 80, 5, 0.05, 42);
    let similar = Word2Vec::cosine(w2v.embedding(0), w2v.embedding(4));
    let unrelated = Word2Vec::cosine(w2v.embedding(0), w2v.embedding(8));
    assert!(similar > unrelated + 0.1, "similar {similar} unrelated {unrelated}");
    let top = w2v.nearest(0, 3);
    assert_eq!(top.len(), 3);
    assert!(top.iter().any(|&(w, _)| w == 4 || w == 2 || w == 3), "neighbors {:?}", top);
}

#[test]
fn deterministic_seed_and_embedding_shapes() {
    let sentences = vec![vec![0, 1, 2], vec![1, 2, 3], vec![2, 3, 0]];
    let a = Word2Vec::train(&sentences, 4, 5, 1, 2, 2, 0.05, 7);
    let b = Word2Vec::train(&sentences, 4, 5, 1, 2, 2, 0.05, 7);
    assert_eq!(a.input, b.input);
    assert_eq!(a.input.len(), 4);
    assert!(a.input.iter().all(|v| v.len() == 5));
    assert_eq!(Word2Vec::cosine(&[1.0, 0.0], &[2.0, 0.0]), 1.0);
    assert_eq!(Word2Vec::cosine(&[0.0, 0.0], &[1.0, 1.0]), 0.0);
}
