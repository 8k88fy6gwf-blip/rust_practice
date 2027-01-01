# Primer 26: Database Internals — Storage Engines, Indexes, Transactions & Query Planning

> How databases store bytes on disk and turn them back into correct, fast answers: pages and buffer pools, B+ trees vs LSM trees, WAL and recovery, MVCC and isolation levels, indexes, join and query planning, columnar analytics, and the Rust database ecosystem.

---

## 0. Roadmap and how to use this primer

A database is a small operating system in a library: it manages memory, files, concurrency, recovery, and query execution. Learn the layers independently, then compose them.

| Stage | Concept | You can explain… |
| :---: | :--- | :--- |
| 1 | Architecture | parser → planner → executor → storage engine → disk |
| 2 | Pages & files | slotted pages, heap files, row formats, checksums |
| 3 | Buffer pool | frame table, latches, LRU/clock eviction, pin counts |
| 4 | Indexes | B+ tree structure, inserts/splits, hash indexes, covering indexes |
| 5 | LSM trees | memtable, WAL, SSTables, compaction, bloom filters, tombstones |
| 6 | Recovery | WAL, ARIES, checkpoints, crash consistency, fsync |
| 7 | Transactions | ACID, anomalies, 2PL, OCC, MVCC, snapshot isolation, SSI |
| 8 | Query execution | iterator model, joins, aggregation, sorting, spilling |
| 9 | Planning & optimization | statistics, selectivity, cost models, join ordering, pushdown |
| 10 | Analytics & frontier | columnar storage, vectorized execution, vector search, distributed SQL |

Companion reading in this repo: [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md), [Primer 03 — Core Data Structures](03_data_structures_primer.md), [Primer 24 — Operating Systems Internals](24_operating_systems_internals.md), and [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md).

---

## 1. Database architecture at a glance

Most SQL databases share a pipeline:

```
SQL text
  │ parser → AST
  ▼
binder / analyzer (names → catalog IDs, types)
  ▼
logical plan → optimizer (rules + cost-based join ordering) → physical plan
  ▼
executor (operators: scan, filter, project, join, aggregate, sort, limit)
  ▼
storage engine (buffer pool → pages → files)
  ├── transaction manager (locks/MVCC, isolation)
  ├── logging/recovery (WAL)
  └── catalog & statistics
```

Two big families:

- **OLTP (row-oriented):** many small point reads/updates; B+ tree indexes, MVCC, write-ahead logging, row storage. Examples: PostgreSQL, MySQL/InnoDB, SQLite, CockroachDB, TiKV, redb.
- **OLAP (columnar):** large scans/aggregations over few columns; columnar compression, vectorized/compiled execution, zone maps, late materialization. Examples: DuckDB, ClickHouse, Snowflake, DataFusion/Arrow, Polars.

The storage engine is independent of the SQL layer. You can pair any engine with any query language — that separation is the most useful design idea in the field.

---

## 2. Pages, files, and row formats

Databases read and write in fixed-size **pages** (4–16 KiB, default 8 KiB in PostgreSQL, 4 KiB in SQLite) because disks and SSDs perform best with aligned block I/O, and pages are the unit of caching, checksums, and atomicity.

- **Heap files:** an unordered collection of pages holding rows (tuples). A row ID (RID) is `(page_id, slot)`. Inserts append to a page with free space; deletes leave holes.
- **Slotted pages:** header with slot array (offset + length) growing from the front, tuple data growing from the back. Indirection lets rows be moved within a page without changing RIDs, and supports fragmentation compaction.
- **Row layout:** tuple header (MVCC visibility, null bitmap, column count), fixed-width fields inline, variable-length fields as offsets into the page or overflow pages (TOAST/large text), optional compression/encryption. Column order matters for padding; sort columns by alignment in compact layouts.
- **Catalog:** system tables describing tables, columns, indexes, constraints, statistics, privileges. Stored in the same storage engine in modern systems (Postgres `pg_catalog`).
- **Atomicity of writes:** a page write can tear on power loss; solutions are checksums + WAL redo (write the full page image after the log is durable when `full_page_writes` is on), rollback journals (SQLite rollback mode; LiteFS replicates the WAL), copy-on-write shadow paging (LMDB, Btrfs), or double-write buffers (InnoDB).
- **Free space management:** freelists, bitmaps, or extent maps track which pages belong to a table/index and which have space.

---

## 3. Buffer pools and caching

Disks and SSDs are orders of magnitude slower than RAM, so the **buffer pool** caches pages in memory.

- **Frame table:** maps `page_id → frame` with metadata (pin count, dirty bit, usage counter, latch). Reading a page pins it (cannot be evicted); the caller unpins when done.
- **Page directory / hash table:** O(1) lookup from page ID to frame; eviction policy chooses a victim unpinned frame.
- **Eviction:** LRU is simple but scan-polluted (a full-table scan evicts everything useful). Databases use Clock/CLOCK-Pro, LRU-K, or segmented LRU with scan resistance. Postgres uses clock-sweep with usage counts.
- **Dirty pages & writeback:** writes go to the buffer pool; eviction must first write dirty pages to disk (or the WAL + checkpoint). Background writers flush proactively to bound recovery time and latency spikes.
- **Latches vs transactions:** latches are short-lived physical locks protecting in-memory structures; transaction locks/MVCC protect logical consistency. Watch the classic lock order (page latch then buffer pool lock) to avoid deadlocks.
- **Buffer pool sizing:** too small → thrashing; too large → checkpoint stalls and double caching with the OS page cache. `O_DIRECT` or explicit cache bypass avoids double buffering for databases that manage their own cache.
- **OS page cache:** still valuable for read-mostly workloads and mmap-based engines (SQLite mmap, LMDB). Measure before choosing.

---

## 4. Indexes and B+ trees

Indexes trade write amplification and space for fast lookups and ordered scans.

- **B+ tree:** all values in leaves, internal nodes store separator keys and child pointers; leaves are linked for range scans. Fanout of hundreds (page size / key size) gives height 3–4 for millions of rows, so point lookups cost 3–4 page reads (mostly cached).
- **Insert:** descend to the target leaf; insert into its sorted slot. If it overflows, split into two leaves and propagate the separator up (possibly splitting the root). **Delete:** remove; if underfull, borrow from a sibling or merge and shrink the tree. Real engines use lazy deletion and fill-factor tuning.
- **Key encoding:** index keys must preserve sort order. Composite keys `(a, b)` encode with memcomparable format (packed big-endian integers, length-prefixed strings); prefix compression and suffix truncation save space (Postgres B-tree deduplication, InnoDB). Avoid random UUID v4 as a clustered primary key (write amplification, fragmentation) — use ULID/UUIDv7/time-ordered keys.
- **Covering / index-only scans:** include extra columns in the index so the query is answered without heap lookups (`CREATE INDEX ... INCLUDE (...)`).
- **Hash indexes:** O(1) equality lookups, no range/order support; used in memory or as hash joins. **Bitmap indexes:** good for low-cardinality columns in analytics. **Full-text:** inverted index with tokenization, stemming, postings, and BM25 ranking.
- **Specialized indexes:** geospatial (R-trees, geohash, S2), vector (HNSW, IVF, DiskANN for nearest neighbor), trigram for `LIKE '%x%'`, BRIN/zone maps for correlated data.
- **Composite index order:** `(a, b)` supports filters on `a` or `(a, b)`, not `b` alone. Index selectivity and query shape decide which indexes pay off; unused indexes only slow writes.

---

## 5. LSM trees

Log-Structured Merge-trees favor write-heavy workloads by turning random writes into sequential I/O.

- **Write path:** append to a **write-ahead log** (durability), insert into an in-memory **memtable** (sorted, often a skip list or B-tree). When the memtable fills, flush it as an immutable **SSTable** (sorted string table) — a run of sorted key-value blocks plus an index, bloom filter, and statistics footer.
- **Read path:** check memtable, then recent SSTables, using each file's **bloom filter** to skip files that cannot contain the key and a sparse index + block cache to find the block. Leveled compaction limit reads to O(levels).
- **Compaction:** merge overlapping SSTables like merge sort, dropping overwritten values and expired tombstones. Strategies: size-tiered (fewer, larger files; high space/write amp), leveled (non-overlapping runs per level; bounded read amp, higher write amp), or hybrid (RocksDB `Level` + `Universal`).
- **Tombstones & delete semantics:** deletes write tombstones; a key is truly gone only when compaction reaches the bottom level. Tombstones must not be dropped early (snapshot reads).
- **Space & write amplification:** compaction rewrites data multiple times (write amp), and obsolete versions occupy space until compacted. Trade-offs: fewer levels → lower write amp but higher read amp.
- **Transactions over LSM:** sequence numbers per write give MVCC snapshots; a transaction writes a batch atomically; conflict detection uses either pessimistic locks or optimistic checks on key ranges.
- **When to choose LSM vs B+ tree:** LSM wins for write-heavy workloads and SSD-friendly sequential writes (RocksDB, TiKV, Cassandra, ScyllaDB); B+ trees win for read-heavy, range-scan, and update-in-place workloads with predictable latency (Postgres, InnoDB, SQLite, redb). Real systems increasingly blend (WiredTiger, Pebble, MyRocks).

---

## 6. Write-ahead logging and recovery

The **write-ahead log (WAL)** guarantees durability and atomicity: before a dirty page reaches disk, the log records describing the change must be durable.

- **Physical vs logical logging:** physical logs record byte-level page changes (easy redo, but large); logical logs record operations (`insert into table X tuple ...`) and can be compact; physiological logs are physical-to-a-page, logical-within-page (ARIES).
- **ARIES recovery:**
  1. *Analysis:* scan the log from the last checkpoint to rebuild the dirty page table, active transaction table, and redo start point.
  2. *Redo:* replay history (repeating all logged changes, even for losers — "repeating history") to restore the exact pre-crash state.
  3. *Undo:* roll back loser transactions using log records + compensation log records (CLRs) so recovery itself is crash-safe.
- **LSNs:** each log record has a log sequence number; pages store the LSN of the last change, letting redo skip already-applied changes (page LSN ≥ record LSN).
- **Checkpoints:** periodically write dirty pages and record a consistent point; fuzzy checkpoints let normal work continue while tracking the dirty page table.
- **Durability knobs:** `fsync` on commit (or group commit to amortize cost), `synchronous_commit` levels, WAL compression, and batching. Acknowledging before fsync risks losing committed transactions.
- **Copy-on-write / shadow paging:** never overwrite live pages; write new pages and atomically flip a root pointer (LMDB, Btrfs). Recovery is trivial (old root remains valid), but write amplification and fragmentation are higher. SQLite instead uses a rollback journal or WAL frames with checksums, not shadow paging.

```rust
#[derive(Debug, Clone)]
enum WalRecord {
    Begin { tx: u64 },
    Write { tx: u64, page: u64, offset: u32, bytes: Vec<u8>, prev_lsn: Option<u64> },
    Commit { tx: u64 },
    Abort { tx: u64 },
    Checkpoint { redo_lsn: u64 },
}

impl WalRecord {
    fn tx_id(&self) -> Option<u64> {
        match self {
            WalRecord::Begin { tx } | WalRecord::Write { tx, .. }
            | WalRecord::Commit { tx } | WalRecord::Abort { tx } => Some(*tx),
            WalRecord::Checkpoint { .. } => None,
        }
    }
}
```

---

## 7. Transactions, concurrency control, and isolation

**ACID:** Atomicity (all-or-nothing, via undo/log), Consistency (constraints/triggers), Isolation (concurrent transactions behave like some serial order or a defined weaker level), Durability (commit survives crash, via WAL/fsync).

### Anomalies

- **Dirty read:** reading uncommitted data.
- **Non-repeatable read:** a second read of the same row sees a different committed value.
- **Phantom read:** a re-executed range query sees new rows.
- **Lost update:** two read-modify-write transactions overwrite each other.
- **Write skew:** two transactions read overlapping data, write disjoint rows, and together violate an invariant (doctors on call).
- **Read skew / inconsistent snapshot:** seeing part of a concurrent multi-row transaction.

### Isolation levels (SQL standard … actual)

- **Read uncommitted:** allows dirty reads (rarely desirable; some engines simply prevent them).
- **Read committed:** no dirty reads; non-repeatable reads and phantoms possible. Default in PostgreSQL and most systems. Statement-level snapshots.
- **Repeatable read:** snapshot per transaction in PostgreSQL (no non-repeatable reads; phantoms still possible in the standard, but Postgres's MVCC snapshot prevents them; write skew still possible). MySQL InnoDB's repeatable read mostly matches snapshot isolation.
- **Serializable:** equivalent to some serial execution. Implementation options: strict two-phase locking, serializable snapshot isolation (SSI, Postgres `SERIALIZABLE`), timestamp ordering, or single-threaded execution.

### Concurrency control mechanisms

- **Two-phase locking (2PL):** acquire locks (shared/exclusive, row/range/predicate) in a growing phase, release in a shrinking phase. Strict 2PL holds locks until commit, preventing cascading aborts. Deadlocks detected via wait-for graphs (victim aborted) or prevented by timestamp ordering (wound-wait/wait-die). Predicate/next-key locks prevent phantoms.
- **MVCC:** every row version has `created_by`/`deleted_by` transaction IDs (or timestamps); readers see versions visible at their snapshot, writers create new versions. Readers don't block writers and vice versa. Costs: version chains, vacuum/purge of dead versions (Postgres autovacuum, InnoDB purge), index entries pointing to old versions.
- **Snapshot isolation (SI):** each transaction reads from a consistent snapshot; first-committer-wins conflict detection on writes. Prevents dirty/non-repeatable/phantom reads but allows write skew (fix with `SELECT ... FOR UPDATE`, materializing conflicts, or SSI).
- **OCC (optimistic concurrency control):** read phase, validation phase (check read set still valid), write phase. Good when conflicts are rare; retries on conflict.
- **Serializable snapshot isolation (SSI):** track rw-dependencies between concurrent transactions; abort on dangerous structures (write-skew cycles) using SIREAD locks. Low overhead for mostly read-only workloads.
- **Deadlocks:** detect with waits-for cycles or provision timeouts; keep transactions short, access rows in a consistent order, and retry aborted transactions with exponential backoff.

### Implementation realities

- **VACUUM & bloat:** MVCC leaves dead tuples; vacuum reclaims space and updates visibility maps/statistics; long-running snapshots block cleanup.
- **Index + MVCC:** indexes point to tuple versions; Postgres uses HOT updates to avoid index churn for non-indexed columns; InnoDB stores rollback pointers in clustered indexes.
- **Constraints:** primary/unique keys implemented via unique indexes (often with a visibility check); foreign keys need locks on referenced rows (or MVCC checks); `CHECK` constraints evaluated per row.
- **Transactions in Rust:** `rusqlite`/`sqlx`/`tokio-postgres`/`diesel` expose transactions; understand the isolation level your driver and server actually use.

---

## 8. Query execution

SQL is declarative: you describe the result, the engine chooses an algorithm. The executor is a tree of **operators** (iterators/Volcano model, or vectorized batches / compiled pipelines).

- **Access paths:** sequential scan (with predicate pushdown), index scan, index-only scan, bitmap heap scan. **Predicate pushdown** filters as early as possible; **projection pushdown** reads only needed columns (crucial for columnar).
- **Joins:**
  - *Nested-loop join:* O(N·M), good with an index on the inner side (index nested-loop).
  - *Hash join:* build hash table on the smaller input, probe with the larger; O(N+M), needs memory (grace hash join partitions to disk).
  - *Sort-merge join:* sort both inputs (or use existing index order), merge; good for large inputs and sorted output.
- **Aggregation:** hash aggregation (group-by hash table) vs sort + streaming aggregation; `COUNT(DISTINCT)` may require sorting or hash sets.
- **Sorting:** external merge sort when data exceeds work memory (`work_mem`), spilling sorted runs to temp files.
- **Expressions & functions:** compile expressions to bytecode or native closures; avoid per-row allocations.
- **Window functions & CTEs:** window functions sort/partition; CTEs may be materialized or inlined (Postgres 12+ inlines non-recursive CTEs when safe).
- **Vectorized vs row-at-a-time:** columnar engines process batches of thousands of values with tight loops, SIMD, and cache-friendly layouts (DuckDB, Velox, DataFusion); JIT compilers (Hyper, compiled expression pipelines) generate specialized code.
- **Late materialization:** in columnar engines, filter on a few columns, then fetch remaining columns only for surviving rows.
- **Parallel execution:** exchange operators partition and merge data across workers; watch for skew and coordination overhead.

---

## 9. Query planning and optimization

The optimizer transforms a logical plan into a physical plan with estimated lowest cost.

- **Catalogs & statistics:** row counts, distinct values, histograms, null fractions, average width, correlation, MCVs (most common values). Stale or missing statistics cause catastrophic plans — run `ANALYZE` and beware parameter sniffing/prepared-statement generic plans.
- **Selectivity estimation:** equality on a unique column ≈ 1/N; ranges from histograms; joins from distinct counts (uniform assumption) or NDV sketches.
- **Cost model:** I/O (sequential vs random page cost), CPU per tuple/operator, memory limits (hash table spills), network for distributed plans. Costs are estimates, not truths; calibrate with `EXPLAIN (ANALYZE, BUFFERS)`.
- **Plan search:** dynamic programming over join orders (left-deep trees for large N), rule-based transformations (predicate pushdown, projection pruning, constant folding, join reordering for FK joins, decorrelation of subqueries), and memo-based search (Cascades/Volcano) with interesting orders (sort orders useful for merge joins or index scans).
- **Rules vs cost:** rules are always-beneficial rewrites; cost-based decisions pick among alternatives (hash vs merge join, index vs seq scan).
- **Distributed planning:** partition pruning, data movement choice (broadcast vs shuffle vs co-locate), predicate/projection pushdown into storage, join distribution (broadcast small side, hash-partition both sides on join keys).
- **Diagnostics:** `EXPLAIN`, `EXPLAIN ANALYZE`, `EXPLAIN (BUFFERS, VERBOSE)`, pg_stat_statements, query stores, `ANALYZE`/`VACUUM`, and `pg_hint_plan` when you must override. Read plans bottom-up: actual rows vs estimated rows is the first thing to check.
- **Index selection:** pick indexes matching filter columns and join keys, covering frequently selected columns; avoid redundant indexes that share a prefix; watch write overhead and bloat.

---

## 10. Columnar analytics, vector search, and the frontier

- **Columnar storage:** values of a column stored contiguously, enabling high compression (dictionary, RLE, bit-packing, delta, FSST, zstd) and reading only referenced columns. Vectors of 1024–65536 rows flow through operators.
- **Zone maps & min/max pruning:** per-row-group statistics let scans skip blocks that cannot match (Parquet row groups, ORC stripes, ClickHouse granules). Needs clustered/sorted data.
- **Late materialization & SIMD:** process selection vectors (row IDs) instead of rows; branch-free loops.
- **Lakehouse formats:** Parquet/ORC/Avro/Arrow IPC + Iceberg/Delta Lake/Hudi for ACID tables and time travel. Arrow is the in-memory columnar interchange standard; DataFusion is a Rust query engine over it.
- **Vector databases:** HNSW (graph, fast approximate nearest neighbor, memory-heavy), IVF-PQ (clustering + product quantization), DiskANN (SSD-resident). Combine vector similarity with metadata filters carefully (pre- vs post-filtering trade-offs).
- **Serverless/distributed SQL:** separation of compute and storage, disaggregated storage with log/ranges (Aurora, Spanner, CockroachDB, Neon), elastic query engines. Consistency/transactions over replicated logs (see Primer 25).
- **Rust ecosystem:** `redb` (pure-Rust embedded B-tree, ACID), `sled` (LSM-style embedded), `rusqlite` (SQLite bindings), `sqlx` (async, compile-time checked queries), `diesel`, `tokio-postgres`, `rocksdb`/`rust-rocksdb`, `datafusion`, `arrow`, `parquet`, `polars`, `duckdb-rs`, `tantivy` (full-text search), `qdrant`/`hnsw_rs` (vectors), `gluesql`, `limbo`/`turso` (SQLite rewrite in Rust).

---

## 11. Build-your-own project ladder

1. **Page store:** fixed 4 KiB pages over a file with a checksum, free-space map, and slotted-page row operations; crash test with a page-write simulator.
2. **Buffer pool:** frame table, pinning, Clock eviction, dirty flush, and a test that random accesses respect capacity.
3. **B+ tree index:** insert/delete/split/merge, range scan iterator, point lookup; property tests against `BTreeMap` on random operation sequences.
4. **Log-structured KV store:** WAL, skip-list memtable, SSTable writer/reader, bloom filter, leveled compaction; verify recovery after killing the process mid-write.
5. **MVCC transactions:** versioned rows, snapshot reads, write-conflict detection, vacuum of dead versions; test isolation levels with concurrent transactions.
6. **Tiny SQL engine:** lexer/parser (see Primer 23), binder, iterator executor with seq scan/filter/project/nested-loop join/hash join/aggregate, then add a cost-based planner with table statistics.
7. **Columnar query engine:** Arrow-backed batches, vectorized filter/project/hash-aggregate, Parquet read/write.
8. **Recovery & durability:** ARIES-style analysis/redo/undo with checkpoints and fuzzy checkpoints; kill and replay tests.
9. **Benchmark & profile:** measure read/write amp, p50/p99 latency, compaction stalls, cache hit rate, and query plans on a generated dataset.

---

## 12. Common pitfalls and glossary

- **Using `SELECT *` and missing indexes:** read plans and measure; index order matters.
- **Long-running transactions/snapshots:** bloat, vacuum stalls, and replication lag; keep transactions short.
- **Unbounded `IN` lists / OR conditions / `LIKE '%x%'`:** plan disasters; consider trigram or search indexes.
- **Assuming repeatable read = serializable:** write skew surprises; use explicit locks, SSI, or serializable isolation for invariants.
- **Ignoring durability knobs:** `synchronous_commit=off` can lose commits; `fsync` failures must be fatal.
- **Unquoted identifiers / type mismatches:** implicit casts can disable index usage.
- **Migration safety:** adding indexes/columns without locking strategy causes outages; use online migrations and lock timeouts.

Glossary: **ACID** (atomicity, consistency, isolation, durability), **ARIES** (recovery algorithm), **B+ tree** (ordered index), **Bloom filter** (probabilistic set membership), **Buffer pool** (page cache), **Columnar** (column-oriented storage), **Compaction** (merging LSM runs), **LSM tree** (log-structured merge tree), **MVCC** (multi-version concurrency control), **OCC** (optimistic concurrency control), **SSTable** (sorted string table), **SSI** (serializable snapshot isolation), **WAL** (write-ahead log), **Zone map** (min/max per block).

Further reading: *Database Internals* (Petrov), *Designing Data-Intensive Applications* (Kleppmann), *Architecture of a Database System* (Hellerstein, Stonebraker, Hamilton), *Readings in Database Systems* ("the Red Book"), CMU 15-445/645 and MIT 6.830/6.5830 courses, *Use The Index, Luke*, SQLite and PostgreSQL internals documentation, and the DuckDB/DataFusion/RocksDB docs. Direct links are in the curated [Reference Library](../../RUST_REFERENCES.md).
