# Projects for Portfolio & Take-Home Interviews

Three self-contained Rust projects (independent Cargo crates) to demonstrate practical interview skills. All build/test with standard Rust; `tokio-service` pulls Tokio and `web-api` pulls Axum/Serde from crates.io.

| Project | What it shows | Build/test |
|---|---|---|
| [`task-cli`](task-cli/) | std-only library + binary design, typed errors, validation, escaped persistence, tests, CLI without external crates | `cd task-cli && cargo test` |
| [`tokio-service`](tokio-service/) | async Tokio service, TCP/HTTP parsing, shared state, tasks, graceful shutdown, integration test | `cd tokio-service && cargo test` |
| [`web-api`](web-api/) | Axum 0.8 + Serde JSON task CRUD API, validation, structured errors, graceful shutdown, router-level tests | `cd web-api && cargo test` |

## How to present these in interviews

- **task-cli (small company / general Rust):** walk through API design (`TaskStore` vs CLI), error enum + `From<io::Error>` + `?`, avoiding `unwrap` on user input, parser corruption reporting, tests. Be ready to add a feature live: due dates, tags, JSON/TOML persistence, edit/undo, or a `Storage` trait with file/in-memory impls.
- **tokio-service (Rust roles):** explain runtime/task model, why `spawn` per connection, `Arc<RwLock<HashMap>>` safety and lock scope, non-blocking async I/O, `select!` shutdown, cancellation and draining considerations. Extend live with TTL, request limits, `/stats`, metrics, or serde/axum.
- **sort-bench (systems/performance roles):** explain the optimization journey, profiling/roofline, SIMD/NEON, work pool/atomics, Rust/C codegen parity — see [`../sort-bench/JOURNEY.md`](../sort-bench/JOURNEY.md) and [`../sort-bench/OPTIMIZATIONS.md`](../sort-bench/OPTIMIZATIONS.md).

## Suggested next project (optional)

Explore the full **300-Project Must-Do Rust Projects Master Catalogue** in [`../catalogue/README.md`](../catalogue/README.md) — covering Tier 0–5, Tier God, LeetCode Tier, and the Algorithms Hall of Fame with explanations, 1200 exercises, progressive hints, references, and an automated Rust grader (`./catalogue/project_grader/pgrade`).
