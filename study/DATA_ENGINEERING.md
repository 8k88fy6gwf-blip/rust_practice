# Data Engineering & Analytics — Active Recall Q&A Bank

Companion to [Primer 34 — Data Engineering & Analytics](../catalogue/primers/34_data_engineering_analytics.md). Drill storage formats, streams, CDC, lakehouses, query planning, and data quality.

<details><summary>What is the difference between row-oriented and columnar storage?</summary>
Row stores keep fields of a record together, ideal for OLTP point accesses. Columnar stores keep values of each column contiguous, enabling compression and reading only needed columns for analytics.
</details>

<details><summary>Name key Parquet features that speed up analytics.</summary>
Column chunks, row groups, dictionary encoding, run-length encoding, min/max statistics, bloom filters, predicate pushdown, and nested column pruning.
</details>

<details><summary>What is Apache Arrow and why is it important?</summary>
A language-independent columnar in-memory format with metadata and zero-copy interchange. It standardizes vectors, validity bitmaps, and IPC, enabling engines to exchange data without serialization/deserialization.
</details>

<details><summary>What is the small-file problem and how is it mitigated?</summary>
Many tiny files each add metadata and open cost, degrading planning and scan throughput. Compaction jobs merge files, partition strategy avoids over-partitioning, and table formats track file statistics.
</details>

<details><summary>What do lakehouse table formats add over raw Parquet files?</summary>
ACID transactions, snapshot isolation and time travel, schema evolution, partition/statistics manifests, concurrent writers, and delete/update support without rewriting all data.
</details>

<details><summary>Compare ETL and ELT.</summary>
ETL transforms data before loading into the target system; ELT loads raw data into a warehouse/lakehouse and transforms it there with SQL/dataframes, leveraging compute elasticity and preserving raw history.
</details>

<details><summary>What are at-least-once, at-most-once, and exactly-once delivery?</summary>
At-least-once may duplicate on retries; at-most-once may lose messages; exactly-once presents each effect once, usually by combining offsets and outputs in a transaction or making sinks idempotent.
</details>

<details><summary>How can a streaming sink be made idempotent?</summary>
Store a stable business key and version/offset, use conditional upserts or deduplication keys, and commit source offsets atomically with output state (or make replay overwrite identical rows).
</details>

<details><summary>What is event time vs processing time?</summary>
Event time is when an event occurred (embedded timestamp); processing time is when the system handles it. Event-time windows produce correct results despite delays when watermarks bound lateness.
</details>

<details><summary>What is a watermark?</summary>
A monotonically advancing estimate that no events earlier than the watermark should arrive. It triggers window closure and late-event handling, trading latency for completeness.
</details>

<details><summary>What is Change Data Capture (CDC)?</summary>
Streaming row-level insert/update/delete events from a database transaction log (WAL/binlog) to downstream systems, usually with snapshot + incremental phases and tombstones for deletes.
</details>

<details><summary>Why does schema evolution need compatibility rules?</summary>
Consumers built against old schemas must still read new data. Avro/Protobuf/Parquet rules differ; additive optional fields are typically backward compatible while renames/type changes require migration/versioning.
</details>

<details><summary>What is predicate pushdown?</summary>
Pushing filter conditions into the scan layer (Parquet/table format/engine) so irrelevant row groups, partitions, and files are skipped before materializing data.
</details>

<details><summary>Why do stale statistics harm query planners?</summary>
Cost-based optimizers choose join orders, join algorithms, and broadcast plans using row counts, NDV, and histograms. Stale stats can cause huge memory usage or terrible join orders.
</details>

<details><summary>When is a broadcast hash join appropriate?</summary>
When one join side is small enough to replicate to every worker, avoiding a shuffle of the large side. The threshold depends on executor memory and concurrency.
</details>

<details><summary>What is vectorized execution and why is it fast?</summary>
Processing batches of column values instead of row-at-a-time callbacks amortizes loop overhead, improves cache locality, enables SIMD, and allows compact type-specialized kernels.
</details>

<details><summary>List the main dimensions of data quality.</summary>
Completeness, freshness, uniqueness, validity/format, accuracy, consistency across datasets, and schema compatibility. Contracts/expectations should fail loudly or quarantine bad data.
</details>

<details><summary>What is data lineage and why does it matter?</summary>
A graph tracing how tables/columns derive from sources through transforms. It supports impact analysis, debugging, compliance audits, and root-cause analysis when dashboards break.
</details>

<details><summary>Name Rust crates for analytics and their roles.</summary>
`arrow`/`parquet` provide columnar data and file I/O; `datafusion` is a SQL query engine over Arrow; `polars` is a DataFrame engine with lazy optimization; `delta-rs`/Iceberg clients manage lakehouse tables.
</details>

<details><summary>How do you test a data pipeline deterministically?</summary>
Use small fixture datasets with expected outputs, property-test transforms against naive implementations, validate schemas/contracts, simulate replays/backfills, and test idempotency under duplicate delivery and failures.
</details>
