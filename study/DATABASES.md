# Database Internals — Active Recall Q&A Bank

Storage engines, B+ trees, LSM trees, WAL/ARIES, MVCC, isolation, query execution and planning. Use with primer 26.

<details><summary>Contrast OLTP and OLAP database workloads and storage layouts.</summary>
OLTP handles many small, concurrent point reads/updates with strong isolation; row-oriented storage, B+ tree indexes, MVCC, and WAL are optimized for low-latency single-row access and predictable writes. OLAP handles large scans and aggregations over few columns; columnar storage compresses each column and reads only referenced columns, with vectorized execution, zone maps, and batch processing. DuckDB, ClickHouse, and Snowflake are examples; Postgres/MySQL/SQLite are OLTP-focused (with varying analytics extensions).
</details>

<details><summary>How does a slotted page store variable-length rows, and why use page indirection?</summary>
A slotted page has a header with a slot array (offset + length per tuple) growing forward from the front and tuple data growing backward from the end. A row ID is (page_id, slot index), so tuples can be compacted/moved within the page without changing RIDs. Pages are the unit of I/O, caching, checksums, and atomicity (typically 4–16 KiB), and row layouts store fixed-width fields inline, offsets for variable fields, and overflow pages for large values.
</details>

<details><summary>What does a buffer pool manage, and how do pinning and Clock eviction work?</summary>
The buffer pool caches pages in memory frames, tracking frame → page mapping, pin counts, dirty bits, and latches. Reading a page pins it so it cannot be evicted until the caller unpins; dirty pages must be written back before reuse. Eviction picks an unpinned victim using Clock/clock-sweep (a reference bit gives second chances, approximating LRU without linked-list updates) or LRU-K variants that resist scan pollution. Latches protect in-memory structures for short critical sections, separate from transaction locks/MVCC.
</details>

<details><summary>Describe B+ tree search, insert with splits, and delete with merges.</summary>
Search descends from the root comparing separators to child pointers until a leaf, then binary-searches sorted slots. Insert places the key in the leaf; if the page exceeds capacity it splits into two leaves, pushes the separator into the parent, and propagates splits to the root (growing height). Delete removes the key; underfull nodes borrow from or merge with a sibling, updating the parent separator. Leaves are linked for range scans. High fanout (hundreds) gives height 3–4 for millions of rows, so lookups need only a few page accesses.
</details>

<details><summary>Why does composite index column order matter, and what are covering and hash indexes?</summary>
A composite index on (a, b) is sorted by a then b, so it supports equality/range filters on a and on (a, b), but not efficiently on b alone (unless skip scan applies). A covering index includes additional columns so the query can be answered from the index without heap lookups (index-only scan). Hash indexes give O(1) equality only, no ordering/range scans; bitmap indexes suit low-cardinality analytic columns; full-text inverted indexes power token search.
</details>

<details><summary>Describe the LSM-tree write path from memory to persistent storage.</summary>
Writes append to a write-ahead log for durability and insert into an in-memory sorted memtable. When the memtable fills it is frozen and flushed as an immutable SSTable (sorted blocks + sparse index + bloom filter + statistics); a new memtable starts. Reads check the memtable then SSTables from newest to oldest, skipping files via bloom filters and using indexes/block caches. Background compaction merges SSTables, discarding obsolete versions and tombstones so reads stay bounded by the number of levels.
</details>

<details><summary>Compare leveled and size-tiered compaction, and explain tombstones and write amplification.</summary>
Size-tiered compaction merges similarly sized runs (lower write amp, higher read/space amp because keys may exist in many runs). Leveled compaction organizes non-overlapping SSTables into levels of increasing size, merging down into the next level (bounded read amp, higher write amp as data is rewritten). Tombstones mark deletions and must be retained until compaction reaches older levels that might contain the key, otherwise deleted rows reappear. Write amplification is total bytes written to disk divided by user bytes.
</details>

<details><summary>When would you choose an LSM tree versus a B+ tree?</summary>
LSMs favor write-heavy workloads and SSDs by turning random writes into sequential flushes/compactions, and compress well (RocksDB, TiKV, Cassandra, ScyllaDB), but compaction causes background I/O and latency variance. B+ trees favor read-heavy workloads, range scans, and update-in-place with more predictable latency and lower read amplification (Postgres, InnoDB, SQLite, redb), while random writes cause page splits and fragmentation. Some engines hybridize (WiredTiger, WiredTiger has Btree), and benchmarks on real access patterns decide.
</details>

<details><summary>What are the three phases of ARIES recovery, and what do LSNs and CLRs do?</summary>
Analysis scans the log from the last checkpoint to rebuild the active transaction table, dirty page table, and redo start LSN. Redo repeats history from the redo start, replaying every logged change (even for loser transactions) and skipping pages whose stored page LSN is already ≥ the record LSN. Undo rolls back uncommitted transactions using log records and writes compensation log records (CLRs) with undo-next pointers so recovery itself is crash-safe and idempotent.
</details>

<details><summary>How do checkpoints and copy-on-write/shadow paging differ for crash consistency?</summary>
A checkpoint flushes dirty pages and records a consistent log position; fuzzy checkpoints let transactions continue while the dirty page table tracks what still needs flushing, bounding recovery time. Copy-on-write/shadow paging never overwrites live pages: changes go to new pages and a root pointer is atomically flipped after the write is durable (LMDB, Btrfs, ZFS), making recovery trivial but increasing write amplification and fragmentation. Page checksums plus full-page writes guard against torn pages.
</details>

<details><summary>Define ACID and name the anomalies that isolation levels address.</summary>
Atomicity: a transaction's changes all happen or none (undo/log). Consistency: constraints and invariants hold at transaction boundaries. Isolation: concurrent transactions behave like some serial or defined weaker order. Durability: committed data survives crashes (WAL + fsync). Anomalies: dirty read (uncommitted data), non-repeatable read (re-reading a row changes), phantom read (range gains rows), lost update (concurrent read-modify-write overwrites), write skew (disjoint writes violate an invariant), read skew (inconsistent partial snapshot).
</details>

<details><summary>Describe read committed, repeatable read/snapshot isolation, and serializable isolation in practice.</summary>
Read committed prevents dirty reads using statement-level snapshots; non-repeatable reads and phantoms remain possible. Repeatable read uses a transaction-long snapshot: PostgreSQL prevents non-repeatable reads and phantoms, while MySQL InnoDB uses next-key locks; snapshot isolation still allows write skew. Serializable guarantees an equivalent serial order via strict 2PL, SSI, or timestamp ordering. PostgreSQL's default is read committed; `SERIALIZABLE` enables SSI and may abort transactions on dangerous cycles.
</details>

<details><summary>Explain strict two-phase locking and two ways to handle deadlocks.</summary>
Strict 2PL has a growing phase acquiring shared/exclusive row or predicate locks and holds all locks until commit (avoiding cascading aborts). Deadlocks form cycles in the waits-for graph: detection aborts a victim, or prevention orders lock requests by transaction timestamp (wait-die/wound-wait). Next-key/predicate locks prevent phantoms. Locks limit concurrency and cause reader/writer blocking, which is why MVCC is popular for read-mostly workloads.
</details>

<details><summary>How does MVCC provide snapshots, and what is write skew under snapshot isolation?</summary>
Each row version records the transaction ID/timestamp that created and deleted it; a read uses its transaction snapshot to see only versions visible at that point, so readers never block writers. Writers create new versions. Write skew occurs when two transactions read overlapping data, write disjoint rows, and together break an invariant (e.g. two doctors both go off call). SI detects write-write conflicts only, not read-write conflicts; fixes include materializing conflicts, explicit row locks, or serializable isolation (SSI).
</details>

<details><summary>How does serializable snapshot isolation (SSI) prevent dangerous cycles, and what does OCC do?</summary>
SSI tracks rw-dependencies (a transaction reading data another concurrently writes) and aborts when a dangerous structure of two consecutive rw-antidependencies appears (potential write-skew cycle), using SIREAD locks that don't block. OCC executes transactions against a snapshot, validates at commit that their read set is unchanged (no concurrent conflicting commits), then applies writes; conflicts cause aborts/retries. OCC is efficient when conflicts are rare, while pessimistic locking suits high-contention writes.
</details>

<details><summary>Why does MVCC require vacuum/purge, and what operational problems cause bloat?</summary>
Updates and deletes leave old versions that may still be visible to older snapshots; vacuum/purge removes dead tuples/index entries and updates visibility maps and statistics. Long-running transactions or replication slots keep snapshots alive, preventing cleanup and causing table bloat and index bloat. PostgreSQL's autovacuum also prevents transaction ID wraparound; tuning vacuum cost limits, monitoring dead tuples, and avoiding long idle-in-transaction sessions are essential operationally.
</details>

<details><summary>Compare nested-loop, hash, and sort-merge joins, including when each is best.</summary>
Nested-loop joins iterate one input per outer row; with an index on the inner side (index nested-loop) they are excellent for selective lookups, otherwise O(N·M). Hash joins build a hash table on the smaller input and probe with the larger in O(N+M), needing memory or grace partitioning to spill to disk. Sort-merge joins sort/merge both inputs (or use existing index order), ideal for large inputs already sorted and for merge joins with range conditions; choice depends on statistics, sizes, and available indexes.
</details>

<details><summary>How does a cost-based query optimizer choose a plan, and what statistics does it need?</summary>
The optimizer enumerates logical/physical alternatives (access paths, join orders, join algorithms) and estimates cost using catalog statistics: row counts, distinct values, null fractions, histograms/MCVs, average width, and correlation. Selectivity estimates multiply predicates (with correlation corrections), and cost models combine I/O, CPU, memory (hash table spills), and network for distributed plans. It applies rules (predicate/projection pushdown, subquery decorrelation) and searches with dynamic programming over join trees; `EXPLAIN (ANALYZE, BUFFERS)` compares estimated vs actual rows to find bad estimates.
</details>

<details><summary>What does a columnar query engine do differently from a row-at-a-time engine?</summary>
Columnar engines store each column contiguously for compression (dictionary, RLE, delta, bit-packing, zstd) and read only referenced columns. Execution processes batches of thousands of values (vectorized) or compiles pipeline code, using selection vectors and late materialization: filter on a few columns, then fetch remaining columns only for surviving rows. Zone maps/min-max per row group enable block skipping; SIMD utilization and cache locality improve dramatically. Arrow is the in-memory columnar interchange format; DataFusion/DuckDB/Velox are examples.
</details>

<details><summary>How do vector indexes work, and which Rust crates cover the database ecosystem?</summary>
Vector indexes answer approximate nearest-neighbor queries: HNSW builds a multi-layer proximity graph and searches greedily (fast, memory-heavy); IVF-PQ clusters vectors and uses product quantization for compact codes; DiskANN keeps a graph on SSD for scale. Metadata filtering before vs after ANN search trades recall and selectivity. Rust crates: `redb` (embedded ACID B-tree), `sled`, `rusqlite`/`libsql`, `sqlx` (async, compile-time-checked queries), `diesel`, `tokio-postgres`, `rocksdb`, `datafusion` + `arrow` + `parquet` (columnar engine), `polars` (dataframes), `tantivy` (full-text search), `qdrant`/`hnsw_rs` (vector search), `duckdb-rs`.
</details>
