# Primer 46: Linguistics, NLP & Knowledge Systems — Language, Retrieval, Parsing & Graphs

> Phonetics/phonology/morphology/syntax/semantics, computational linguistics, tokenization, language models, IR/BM25, parsing, embeddings, knowledge graphs, ontologies, and Rust NLP tooling.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Linguistics foundations: sounds, words, syntax, meaning, pragmatics | [Primer 40 — Education, Accessibility & HCI](40_education_accessibility_hci.md) |
| 2 | Classic NLP: tokenization, morphology, tagging, parsing, IR | `ALG-77`, `ALG-78`, `ALG-80` |
| 3 | Modern NLP: embeddings, transformers, evaluation, safety | [Primer 21 — LLM & AI Crash Course](21_llm_ai_crash_course.md) |
| 4 | Knowledge graphs, ontologies, reasoning, Rust tooling | [Primer 26 — Database Internals](26_database_internals.md) |

Language is hierarchical, ambiguous, and context-dependent. Computational systems need explicit representations and rigorous evaluation; fluent output is not the same as understanding or correctness.

## Linguistics foundations

**Phonetics** studies speech sounds (articulation/acoustics/perception), **phonology** sound systems and rules/features; **morphology** word structure (roots, affixes, inflection/derivation, agglutination); **syntax** phrase structure and dependencies (constituency trees, dependency trees, movement, agreement); **semantics** compositional meaning (predicate logic, lambda calculus, quantifiers, scope, events); **pragmatics** context/intonation/speech acts/ implicature; **sociolinguistics** variation, dialects, code-switching, language change.

Cross-linguistic diversity matters: morphology can be rich (Finnish/Turkish), word order varies, writing systems and tokenization differ (Chinese/Japanese no spaces; Arabic diacritics; bidirectional scripts). Evaluation and tokenizers built only for English often fail globally.

## Classical NLP and information retrieval

Pipeline stages: text normalization, tokenization, sentence segmentation, morphological analysis/stemming/lemmatization, POS tagging, chunking, named-entity recognition, syntactic parsing (CFG/CYK, Earley, dependency parsing), coreference, semantic role labeling, dialogue/ discourse.

**Tokenization** for subword models: BPE, WordPiece, Unigram (`ALG-77`). Byte-level tokenizers handle arbitrary Unicode but tokens may split characters; subword fertility affects cost and morphosyntax.

**Information retrieval**: inverted index (term -> posting list with doc IDs/frequencies/positions), boolean queries, phrase/proximity search, compression (delta/varint), ranking with TF-IDF/BM25:
`score = sum_t IDF(t) * (tf * (k1 + 1)) / (tf + k1 * (1 - b + b * |d|/avgdl))`.
IR evaluation: precision/recall, MAP, MRR, NDCG@k, with held-out queries and relevance judgments. Retrieval-augmented generation (RAG) combines BM25/dense retrieval with LLMs; chunking, citation grounding, and hallucination checks matter.

**Parsing and knowledge extraction**: context-free grammars for syntax, PCFGs for probabilistic disambiguation, dependency parsing (transition/ graph-based), semantic parsing to logical forms. Named entity linking connects mentions to knowledge-base IDs; relation extraction builds triples.

```rust
// Minimal BM25 scoring for one query term (illustrative; see labs/nlp-search-lab).
pub fn bm25_term(tf: f64, df: f64, n_docs: f64, doc_len: f64, avgdl: f64, k1: f64, b: f64) -> f64 {
    let idf = ((n_docs - df + 0.5) / (df + 0.5) + 1.0).ln();
    idf * tf * (k1 + 1.0) / (tf + k1 * (1.0 - b + b * doc_len / avgdl))
}
```

## Modern NLP and evaluation

Neural NLP: word embeddings (`ALG-78`), contextual transformers (attention, pretraining/fine-tuning), sequence-to-sequence translation/summarization, speech (ASR/TTS), multimodal models. Training/inference requires tokenization consistency, batching, numerical precision, and data licensing/consent. Evaluate with task-specific metrics (BLEU/chrF/ROUGE are imperfect; exact match/F1 for QA; WER for ASR; human evaluation for generation, including harmfulness/faithfulness/bias). Report confidence intervals and disaggregate performance by dialect/language/length.

Data contamination (train/test overlap), benchmark leakage, and annotation bias are major validity threats. Interpretability/attribution and uncertainty estimation are active areas; avoid overclaiming "understanding". Safety: prompt injection, data exfiltration, misinformation, copyright, and accessibility require system-level defenses, not just model prompts.

## Knowledge graphs and ontologies

A knowledge graph (KG) stores entities and typed relations as triples `(subject, predicate, object)` or property graphs. **RDF** uses IRIs/blank nodes/literals and SPARQL queries; **OWL/RDFS** describe classes, properties, subclass/subproperty, cardinalities, disjointness; JSON-LD makes JSON graph-friendly. Schema.org is common for web structured data. Reasoning (RDFS/OWL entailment, transitive closure) derives implicit facts; SHACL validates constraints. Graph databases (Neo4j/Cypher, SPARQL stores) support traversals; embeddings (TransE/RotatE/GNNs) support link prediction but need rigorous evaluation without leakage.

Entity resolution/deduplication (blocking + similarity), provenance/trust, temporal validity, and versioning are hard. LLM-generated triples require verification against sources and schema; hallucinated relations can pollute KGs.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `unicode-segmentation`, `unicode-normalization`, `unicode-bidi` | Grapheme/word boundaries, normalization, bidirectional text |
| `tokenizers` (Hugging Face) | Fast BPE/WordPiece/Unigram tokenizers |
| `oxigraph` | RDF triples/SPARQL store and querying |
| `sophia` | RDF/OWL/SPARQL toolkit |
| `tantivy` | Full-text search engine (BM25, indexing, query language) |
| `candle` / `tch` | Local model inference (check feature/platform) |
| `polars` / `arrow` | Tabular NLP evaluation/datasets |
| `serde` / `quick-xml` | JSON-LD/XML/text interchange |

## Testing and linguistic rigor

- Unit tests on Unicode edge cases (graphemes, combining marks, emoji ZWJ, Turkish casing, RTL mixed scripts).
- Golden tokenization/parse trees and retrieval judgments; property tests for index invariants and rank monotonicity.
- Evaluate on multilingual/dialectal and out-of-domain data; report slices and uncertainty; test adversarial inputs/prompt injection.
- For KGs: schema validation (SHACL), query correctness vs brute force, blank-node/IRI handling, and provenance tracking.

## Hands-on exercises

1. Implement Unicode-aware grapheme/word tokenization and compare against `unicode-segmentation` on tricky emoji/Indic/Arabic text.
2. Build an inverted index with BM25 and positional phrase queries; evaluate NDCG on a small relevance set.
3. Train BPE/Unigram tokenizers on multilingual corpora and analyze token fertility.
4. Implement CYK/Earley parsing for a small grammar and test ambiguous sentences.
5. Load RDF triples into an in-memory store, run SPARQL/pattern queries, and implement transitive closure with cycle handling.
6. Build a small entity linker with blocking and evaluate precision/recall manually on a labeled set.

## Further reading

- [Rust `unicode-segmentation` documentation](https://docs.rs/unicode-segmentation/latest/unicode_segmentation/)
- [Rust `tantivy` documentation](https://docs.rs/tantivy/latest/tantivy/)
- [Rust `oxigraph` documentation](https://docs.rs/oxigraph/latest/oxigraph/)
- [Rust `sophia` documentation](https://docs.rs/sophia/latest/sophia/)
- [Rust `tokenizers` documentation](https://docs.rs/tokenizers/latest/tokenizers/)
- [W3C RDF 1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/)
- [W3C SPARQL 1.1 Query Language](https://www.w3.org/TR/sparql11-query/)
- [Universal Dependencies guidelines](https://universaldependencies.org/guidelines.html)
