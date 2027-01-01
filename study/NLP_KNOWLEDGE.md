# Linguistics, NLP & Knowledge Systems — Active Recall Q&A Bank

Companion to [Primer 46 — Linguistics, NLP & Knowledge Systems](../catalogue/primers/46_linguistics_nlp_knowledge.md). Covers linguistics foundations, classical NLP, IR/BM25, modern evaluation, and knowledge graphs.

<details><summary>Name the core levels of linguistic analysis.</summary>
Phonetics (speech sounds), phonology (sound systems/rules), morphology (word structure), syntax (sentence structure), semantics (meaning), pragmatics (context/use), plus discourse and sociolinguistics.
</details>

<details><summary>Why is Unicode-aware tokenization necessary?</summary>
Characters/graphemes differ across scripts: combining marks, emoji ZWJ sequences, Indic clusters, RTL text, and languages without spaces. Naive ASCII/split logic corrupts tokens and breaks normalization/casing.
</details>

<details><summary>What is the difference between stemming and lemmatization?</summary>
Stemming heuristically strips affixes (often producing non-words, e.g., "studies" -> "studi"); lemmatization uses morphology/lexicons to produce valid base forms ("studies" -> "study").
</details>

<details><summary>What is an inverted index?</summary>
A mapping from terms to posting lists of documents (and positions/frequencies) enabling fast keyword, phrase, and ranked retrieval without scanning all documents.
</details>

<details><summary>What is BM25 and what do k1 and b control?</summary>
A probabilistic ranking function using term frequency, inverse document frequency, and document length normalization. `k1` controls term-frequency saturation; `b` controls length normalization.
</details>

<details><summary>Why are positional posting lists needed?</summary>
They store term positions within documents, enabling phrase queries, proximity search, and snippet highlighting that document-level frequency alone cannot support.
</details>

<details><summary>What is NDCG@k?</summary>
Normalized Discounted Cumulative Gain at k: sums graded relevance discounted by log position, normalized by ideal ranking. It rewards placing highly relevant results near the top.
</details>

<details><summary>What are BPE, WordPiece, and Unigram tokenizers?</summary>
Subword tokenization methods: BPE iteratively merges frequent symbol pairs; WordPiece greedily longest-matches pieces with continuation markers; Unigram learns a vocabulary and segments by maximizing likelihood (Viterbi).
</details>

<details><summary>What is tokenizer fertility and why does it matter?</summary>
Average number of subword tokens per word/character across languages; high fertility increases cost/latency and may hurt multilingual fairness and context usage.
</details>

<details><summary>What is a context-free grammar and how does CYK parse?</summary>
A grammar of terminal/nonterminal rewrite rules. CYK converts to Chomsky Normal Form and fills a DP table over spans combining splits, O(n^3 |G|), to decide membership/parse.
</details>

<details><summary>What is the difference between constituency and dependency parsing?</summary>
Constituency represents nested phrases (NP/VP trees); dependency represents head-dependent links with grammatical relations, more compact and common for many languages.
</details>

<details><summary>What is the difference between precision, recall, and F1?</summary>
Precision = true positives / predicted positives; recall = true positives / actual positives; F1 is harmonic mean. Class imbalance and task costs determine which matters.
</details>

<details><summary>Why is BLEU only a rough translation metric?</summary>
It measures n-gram precision overlap with references (with brevity penalty) and correlates imperfectly with human judgment of adequacy/fluency, especially for morphologically rich languages or valid paraphrases.
</details>

<details><summary>What is retrieval-augmented generation (RAG)?</summary>
Combining a retrieval system (BM25/dense/hybrid) with a generator that conditions on retrieved passages, improving factual grounding and allowing updates without retraining—but still vulnerable to bad retrieval and hallucination.
</details>

<details><summary>What are the main evaluation threats in modern NLP benchmarks?</summary>
Train/test contamination, benchmark overfitting, data leakage, narrow English-centric evaluation, annotation bias, and optimizing metrics that don't reflect real-world utility or harm.
</details>

<details><summary>What is an RDF triple?</summary>
A statement `(subject, predicate, object)` where subjects/predicates are IRIs (or blank nodes) and objects can be IRIs, blank nodes, or literals. A set of triples forms an RDF graph.
</details>

<details><summary>What is SPARQL used for?</summary>
Querying RDF graphs with graph patterns, filters, optional joins, aggregation, and property paths; it is the standard query language for RDF/knowledge graphs.
</details>

<details><summary>What is OWL/RDFS reasoning?</summary>
RDFS defines basic classes/properties (subclass/subproperty, domain/range); OWL adds expressive description logic constructs (cardinality, disjointness, equivalence) enabling entailment of implicit facts.
</details>

<details><summary>What is entity linking?</summary>
Resolving ambiguous mentions in text to canonical knowledge-base entities using context, prior probability, and type/consistency features; evaluation uses accuracy/F1 on linked mentions.
</details>

<details><summary>Name Rust crates for NLP, search, and knowledge graphs.</summary>
`unicode-segmentation`/`unicode-normalization`/`unicode-bidi` for text, `tokenizers` for subword models, `tantivy` for full-text search/BM25, `oxigraph`/`sophia` for RDF/SPARQL, and `polars`/`serde` for datasets/interchange.
</details>
