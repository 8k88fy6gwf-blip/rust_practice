# Primer 32: Bioinformatics & Computational Biology — Sequences, Genomics & Biological Data

> Alignment, indexing, assembly, variants, phylogenetics, omics formats, and performant reproducible Rust pipelines for biological data.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Molecular biology basics, sequence formats, quality control | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 2 | Alignment algorithms and indexes, assembly, variants | `ALG-28`, `ALG-93`, `ALG-94` |
| 3 | Phylogenetics, omics, reproducible pipelines | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 4 | Performance engineering and Rust ecosystem | [Primer 31 — Numerical Computing](31_mathematics_numerical_computing.md) |

Biological data is large, noisy, and semantically rich; correctness depends on reference genome versions, coordinate conventions, strand orientation, and metadata provenance.

## Molecular data representations

DNA/RNA are sequences over `{A,C,G,T/U}` (plus ambiguous IUPAC symbols); proteins are 20-amino-acid strings with chemical properties. The central dogma (DNA -> RNA -> protein) underpins variants and expression analysis.

Common formats:
- **FASTA/FASTQ**: sequences and per-base Phred quality scores (`Q = -10 log10 p_error`).
- **SAM/BAM/CRAM**: read alignments with CIGAR strings, flags, mapping quality, and optional tags; BAM is binary, CRAM is reference-compressed.
- **VCF/BCF**: variant calls with REF/ALT, genotype likelihoods, INFO/FORMAT fields.
- **GFF3/GTF/BED**: genomic features and intervals.
- **HDF5/AnnData/Zarr**: matrix and omics datasets (single-cell counts, methylation).

Always track coordinate systems: SAM/VCF/BED are 1-based for some fields and 0-based half-open for others; off-by-one errors corrupt annotations. Reference FASTA versions (GRCh38, mm39) and contig naming (`chr1` vs `1`) must match across tools.

## Alignment and indexing

Global alignment (Needleman-Wunsch) uses linear or affine gap penalties; local alignment (Smith-Waterman) finds best local matches using scoring matrices (BLOSUM62). Dynamic programming is `O(nm)`; banded alignment, bit-parallel Myers, and SIMD Farrar speed up practical cases. For reads, seed-and-extend indices dominate:

- **Suffix array / FM-index**: BWT + rank/select enables `O(m)` substring search without scanning the text; compressed indexes underpin Bowtie/BWA/STAR-like tools.
- **K-mer hash tables/minimizers**: fast seeded lookup for long reads and overlap detection, with memory/sensitivity tradeoffs.
- **Minimizers/syncmers**: sketch long reads for overlap and draft assembly.

Quality control matters: adapter trimming, low-quality tail clipping, duplicate marking, and contamination screening affect downstream calls. Validate aligners on synthetic reads with known ground-truth alignments and CIGAR operations.

## Genome assembly and variants

Sequencing reads are short or long fragments from unknown chromosomes. Overlap-Layout-Consensus (OLC) suits long reads; **de Bruijn graph** assemblers (`ALG-93`) break reads into k-mers and represent overlaps as edges between `(k-1)`-mers. Repeats create branches, tips, and bubbles requiring graph cleaning and paired-end/long-read scaffolding. Metrics include contiguity (N50, L50), completeness (BUSCO), and misassembly checks.

Variant calling pipelines align reads, compute pileups, call SNPs/indels (likelihood models, haplotype assembly), and filter by depth, quality, strand bias, and population allele frequency (gnomAD). Somatic calling requires matched normal and careful contamination/ploidy handling. Benchmark against GIAB truth sets, report precision/recall, and never reuse variant data across incompatible genome builds.

## Phylogenetics and comparative genomics

Distance-based methods (**UPGMA**, **neighbor-joining**, `ALG-94`) build trees from distance matrices; maximum parsimony and maximum likelihood optimize character evolution models. Branch support comes from bootstrapping. Multiple sequence alignment is itself hard; progressive and consistency-based aligners trade speed for accuracy. Always inspect trees for long-branch attraction and rooting assumptions, and serialize trees with Newick metadata.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `bio` (rust-bio) | K-mers, suffix arrays/BWT, FM-index, alignment, I/O |
| `noodles` | Modular BAM/CRAM/SAM/VCF/BED/GFF/FASTQ parsing and writing |
| `needletail` | Fast FASTA/FASTQ parsing |
| `rust-htslib` | Bindings to HTSlib for SAM/BAM/VCF compatibility |
| `polars` / `arrow` | Tabular variant/expression and single-cell analytics |
| `nalgebra` | Matrix algebra for statistics and phylogenetics |
| `rayon` | Parallel read processing and k-mer counting |
| `serde` / `prost` | Metadata and schema tooling |

Prefer streaming parsers over loading whole chromosomes; validate headers and reject malformed records explicitly. Avoid unnecessary String allocation per read by using slice-based record views.

## Testing, reproducibility, and ethics

- Use synthetic reads with injected variants/errors to unit-test alignment and variant logic.
- Golden-file tests on small BAM/VCF/FASTQ fixtures; check checksums of reference sequences.
- Track provenance with `WorkflowDescriptionLanguage`/Nextflow/Snakemake manifests (or Rust orchestrators), container digests, and tool versions.
- Handle patient genomic data under HIPAA/GDPR/consent rules; de-identify, encrypt at rest, and restrict access.
- Be careful with clinical interpretation: research tools must not be used for diagnosis without validated pipelines and regulatory review.

## Hands-on exercises

1. Implement Smith-Waterman with affine gaps and traceback; compare to a fast library on synthetic reads.
2. Build an FM-index for a small genome and answer exact pattern queries with rank/select.
3. Assemble synthetic reads with a de Bruijn graph and evaluate N50 vs k-mer choice.
4. Parse FASTQ with quality filtering and compute per-cycle quality and GC distributions.
5. Reconstruct a phylogenetic tree with neighbor-joining and compare with a known additive tree.
6. Write a reproducible pipeline manifest and verify deterministic outputs across runs.

## Further reading

- [rust-bio documentation](https://docs.rs/bio/latest/bio/)
- [noodles documentation](https://docs.rs/noodles/latest/noodles/)
- [SAM/BAM specification](https://samtools.github.io/hts-specs/SAMv1.pdf)
- [VCF specification](https://samtools.github.io/hts-specs/VCFv4.2.pdf)
- [HTSlib documentation](https://www.htslib.org/doc/)
- [Biopython tutorial and cookbook](https://biopython.org/DIST/docs/tutorial/Tutorial.html)
- [NCBI BLAST documentation](https://blast.ncbi.nlm.nih.gov/doc/blast-help/)
