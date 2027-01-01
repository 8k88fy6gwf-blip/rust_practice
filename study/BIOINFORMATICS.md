# Bioinformatics & Computational Biology — Active Recall Q&A Bank

Companion to [Primer 32 — Bioinformatics & Computational Biology](../catalogue/primers/32_bioinformatics_computational_biology.md). Covers sequence formats, alignment, indexes, assembly, variants, phylogenetics, omics, and Rust tooling.

<details><summary>What do FASTA and FASTQ files store?</summary>
FASTA stores sequence records (identifier/description plus sequence). FASTQ adds per-base Phred quality scores, typically four per record line groups (header, sequence, plus line, quality).
</details>

<details><summary>How is Phred quality score Q related to error probability?</summary>
`Q = -10 log10(p_error)`, so Q20 is 1% error, Q30 is 0.1% error. Quality values guide trimming, merging, and variant-calling likelihoods.
</details>

<details><summary>What are the main coordinate conventions to watch in genomics?</summary>
BED intervals are 0-based half-open; VCF positions are 1-based and include the anchor base for indels; SAM uses 1-based positions with CIGAR operations; GFF/GTF are 1-based inclusive. Mixing conventions causes off-by-one bugs.
</details>

<details><summary>What does a SAM CIGAR string encode?</summary>
CIGAR describes alignment operations such as match/mismatch (`M`), insertion (`I`), deletion (`D`), soft/hard clipping (`S`/`H`), and skipped regions (`N`), in read-to-reference order.
</details>

<details><summary>Compare global and local sequence alignment.</summary>
Needleman-Wunsch global alignment aligns entire sequences end-to-end; Smith-Waterman local alignment finds the highest-scoring local substring pair, resetting negative scores to zero. Both use dynamic programming.
</details>

<details><summary>What is affine gap alignment and why is it used?</summary>
Affine gap scoring penalizes opening a gap (`gap_open`) plus extending it (`gap_extend`), matching biology where one indel event is more likely than many independent gaps. It requires three DP matrices/states.
</details>

<details><summary>What does a suffix array / FM-index enable?</summary>
Exact substring queries in `O(m)` time for pattern length m using BWT rank/select, with compressed representations for large genomes. It is the basis of many short-read aligners.
</details>

<details><summary>Why use minimizers in long-read alignment and assembly?</summary>
Minimizers select a deterministic subset of k-mers per window, reducing index size and matching cost while preserving shared sequence between reads for seeding overlaps.
</details>

<details><summary>How does a de Bruijn graph assembler represent reads?</summary>
Nodes are `(k-1)`-mers and each k-mer from reads is a directed edge from its prefix to suffix. Repeats create branches; graph cleaning (tips, bubbles) and path compaction yield contigs.
</details>

<details><summary>What is N50 and how is it computed?</summary>
Sort contig lengths descending and sum until reaching 50% of total assembly length; the last added contig length is N50. Larger N50 indicates a more contiguous assembly (but not necessarily correctness).
</details>

<details><summary>What causes assembly errors?</summary>
Sequencing errors, low coverage, repeats longer than reads/k-mers, heterozygosity, chimeric reads, and contamination. Choosing k-mer size trades repeat resolution against coverage/sensitivity.
</details>

<details><summary>What is the difference between UPGMA and neighbor-joining?</summary>
UPGMA assumes a molecular clock (ultrametric distances) and clusters by average linkage; neighbor-joining corrects for unequal rates using Q-matrix branch length estimation for additive trees.
</details>

<details><summary>Why is reference genome build a critical validation item?</summary>
Positions and alleles are only meaningful relative to a specific assembly (e.g., GRCh38 vs GRCh37). Mixing builds causes wrong annotations and false variant calls; contig naming must also match.
</details>

<details><summary>What is the difference between VCF and BCF?</summary>
VCF is a human-readable text variant format; BCF is its binary, compressed counterpart used by bcftools/htslib for efficient I/O and indexing.
</details>

<details><summary>How should variant calling be benchmarked?</summary>
Use truth sets (e.g., GIAB) with matched genome build and confident regions, compute SNP/indel precision and recall, stratify by complexity/depth, and evaluate reproducibility across replicates.
</details>

<details><summary>What is single-cell RNA-seq preprocessing and why is it sparse?</summary>
Cells are partitioned and their mRNA capture is incomplete, so count matrices are sparse (many zero counts). QC removes low-quality/doublet cells and normalization/integration corrects technical variation before clustering.
</details>

<details><summary>Why is reproducibility harder in bioinformatics than in typical software?</summary>
Pipelines depend on reference builds, large external databases, tool versions, and nondeterministic parallel execution. Pinning container digests, references, and parameters and recording manifests is essential.
</details>

<details><summary>Name Rust crates for bioinformatics and their roles.</summary>
`bio` (rust-bio) provides k-mers, suffix arrays/FM-index, alignment, and I/O; `noodles` provides modular parsers/writers for SAM/BAM/VCF/BED/FASTQ; `needletail` provides fast FASTA/FASTQ parsing.
</details>

<details><summary>What privacy/regulatory issues arise with genomic data?</summary>
Genomic data is immutable, uniquely identifying, and covers relatives; treat it as highly sensitive under HIPAA/GDPR, require consent and access controls, encrypt at rest/in transit, and avoid re-identification risks in released cohorts.
</details>
