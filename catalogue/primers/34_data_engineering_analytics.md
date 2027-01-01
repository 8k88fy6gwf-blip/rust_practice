# Primer 34: Data Engineering & Analytics — Pipelines, Warehouses, Streams & Query Engines

> Batch and stream processing, columnar formats, lakehouses, CDC, query planning, data quality, and Rust engines for reliable analytics at scale.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Data modeling, storage formats, partitioning | [Primer 26 — Database Internals](26_database_internals.md) |
| 2 | Batch/stream processing, orchestration, CDC | [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md) |
| 3 | Query engines, lakehouse tables, performance | [Primer 23 — Compilers & VMs](23_compilers_interpreters_vms.md) |
| 4 | Quality, governance, lineage, reproducible pipelines | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Data engineering is software engineering for data contracts: deterministic transformations, idempotent writes, observable pipelines, and clear ownership of datasets.

## Batch vs streaming and ETL/ELT

**Batch** processes bounded windows (hourly/daily) with high throughput; **stream** processes unbounded events continuously (Kafka/Kinesis/Pulsar, Flink, Materialize). **ETL** transforms before loading a warehouse; **ELT** loads raw data and transforms inside the warehouse/lakehouse using SQL models (dbt-style). Choose based on cost, latency needs, governance, and reproducibility.

A data pipeline has sources, ingestion, raw/bronze storage, cleaned/silver tables, curated/gold marts, and serving layers. Each stage needs schema contracts, freshness SLAs, backfillability, and owner metadata.

## Columnar storage and lakehouse formats

Analytics workloads read few columns over many rows; columnar formats enable projection, compression, and vectorized execution:
- **Parquet**: column chunks, row groups, dictionary/RLE encoding, statistics/min-max, predicate pushdown, nested repetition/definition levels.
- **ORC**: similar columnar layout with indexes/stripes.
- **Avro**: row-oriented schema evolution for streaming and Kafka.
- **Arrow**: in-memory columnar standard for zero-copy interchange between engines; RecordBatch/arrays with validity bitmaps.

Partition pruning (date/country) and file compaction (avoid small-file problem) dominate query performance. **Lakehouse table formats** (Delta Lake, Apache Iceberg, Apache Hudi) add ACID transactions, snapshots/time travel, schema evolution, and manifest-based metadata on object storage. The metadata layer, not the file format alone, enables safe concurrent writes and efficient planning.

## Streaming semantics and CDC

Event streams are partitioned ordered logs with replay. Delivery can be at-least-once (common), at-most-once, or exactly-once (achieved with idempotent sinks/transactions across source offsets and output). Design **idempotent upserts** keyed by business keys with version/offset checks so retries are harmless.

Event-time processing needs **watermarks** to bound lateness (`window closes when watermark >= window_end`), allowed lateness, and triggers for late data. Stateful operators (aggregations, joins, deduplication) need state stores, changelog topics, and checkpointing.

**Change Data Capture** streams database row changes from transaction logs (Debezium, WAL/binlog decoders). Keep schema registry compatibility, handle snapshot + incremental phases without duplicates, and propagate primary-key/deletion semantics (tombstones) downstream.

## Query engines and planning

SQL engines parse -> bind/catalog -> logical plan -> optimize -> physical plan -> execute in vectorized pipelines. Key optimizations: predicate pushdown, projection pruning, join reordering (hash/merge/sort joins), broadcast for small dimensions, common subexpression elimination, and adaptive execution. Cost estimators rely on table statistics (row counts, NDV, histograms); stale statistics cause bad plans.

```rust
// DataFusion-style planning/execution sketch (see docs.rs/datafusion for real API).
use datafusion::prelude::*;

#[tokio::main]
async fn main() -> datafusion::error::Result<()> {
    let ctx = SessionContext::new();
    ctx.register_csv("events", "events.csv", CsvReadOptions::new()).await?;
    let df = ctx.sql("SELECT country, count(*) AS n FROM events GROUP BY country ORDER BY n DESC LIMIT 10").await?;
    df.show().await?;
    Ok(())
}
```

Columnar vectorized execution, dictionary-encoded strings, late materialization, and cache-conscious hash aggregation are major performance levers. Measure with realistic data and check correctness against a naive reference on small inputs.

## Data quality, lineage, and governance

Quality dimensions: completeness, freshness, uniqueness, validity, accuracy, consistency, and schema compatibility. Implement expectations/contracts at ingestion and transformations; quarantine bad records instead of silently dropping them. Lineage tracks table/column dependencies from source to dashboard; catalogs store ownership, schemas, tags, and PII classification.

GDPR/HIPAA/CCPA considerations: minimization, purpose limitation, retention/deletion, access controls, audit logs, and tokenization/pseudonymization. Avoid copying PII into logs, test fixtures, or ungoverned dev buckets.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `arrow` / `arrow-rs` | Columnar arrays, RecordBatch, compute kernels, IPC/Parquet reader/writer |
| `parquet` | Parquet metadata, encodings and I/O |
| `datafusion` | SQL query planner/executor over Arrow |
| `polars` | DataFrame engine with lazy query optimization |
| `delta-rs` / `iceberg-rust` | Lakehouse table format clients (check maturity/API stability) |
| `rdkafka` / `rdkafka-sys` | Kafka client bindings |
| `tokio` / `tonic` | Async ingestion and gRPC/protobuf services |
| `serde` / `avro-rs` / `prost` | Serialization and schema evolution |

## Reliability and testing

- Unit-test transformations on small deterministic fixtures; property-test aggregations and joins against a naive implementation.
- Contract/schema tests in CI; golden datasets; freshness and volume anomaly checks.
- Replay/backfill drills: verify pipelines can reprocess historical partitions idempotently.
- Fuzz file/format parsers with cargo-fuzz; benchmark with realistic column cardinalities and skew.
- Monitor lag, throughput, failure rate, duplicate rate, and freshness; alert on SLOs.

## Hands-on exercises

1. Write a streaming CSV/JSON ingestion job into partitioned Parquet with schema validation and dead-letter handling.
2. Implement an idempotent upsert sink keyed by business key and replay a Kafka-like event log.
3. Compare Polars/DataFusion plans and runtimes for a join+aggregation query; inspect predicate/projection pushdown.
4. Build a CDC handler that applies inserts/updates/deletes with tombstones and snapshots.
5. Define data-quality expectations and a lineage graph for a small warehouse model.
6. Run a backfill simulation ensuring exactly-once visible results under retries.

## Further reading

- [Apache Arrow columnar format specification](https://arrow.apache.org/docs/format/Columnar.html)
- [Apache Parquet documentation](https://parquet.apache.org/docs/)
- [Apache DataFusion documentation](https://datafusion.apache.org/)
- [Rust `arrow` documentation](https://docs.rs/arrow/latest/arrow/)
- [Rust `datafusion` documentation](https://docs.rs/datafusion/latest/datafusion/)
- [Delta Lake documentation](https://docs.delta.io/)
- [Apache Flink documentation — event time and watermarks](https://nightlies.apache.org/flink/flink-docs-stable/docs/concepts/time/)
