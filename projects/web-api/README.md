# web-api — Axum + Serde + Tokio JSON task service

A deeper async/web project building on `tokio-service`: proper HTTP framework routing, typed JSON with `serde`, validation, structured errors, shared async state, graceful shutdown, and router-level integration tests.

## Endpoints

| Method | Path | Body | Response |
|---|---|---|---|
| GET | `/health` | — | `{"status":"ok"}` |
| GET | `/tasks` | — | array of tasks sorted by id |
| POST | `/tasks` | `{"title":"...", "priority"?:1..=5}` | `201` created task |
| GET | `/tasks/{id}` | — | task or `404 {"error":...}` |
| PUT | `/tasks/{id}` | `{"title"?:..., "done"?:..., "priority"?:...}` | updated task |
| DELETE | `/tasks/{id}` | — | `204` or `404` |

## Run & test

```bash
cd projects/web-api
cargo test
cargo run
curl -X POST localhost:3000/tasks -H 'content-type: application/json' -d '{"title":"learn axum","priority":5}'
curl localhost:3000/tasks
curl -X PUT localhost:3000/tasks/1 -H 'content-type: application/json' -d '{"done":true}'
curl -X DELETE localhost:3000/tasks/1
```

## Architecture & interview talking points

- **Axum routing + extractors:** `Router` with `State<AppState>`, `Json<T>`, `Path<u64>`; handlers are async functions returning `Result<Json<T>, ApiError>`.
- **Serde:** `#[derive(Serialize, Deserialize)]`, `#[serde(default)]` optional fields, partial updates with `Option<T>`; validation in handlers (non-empty/≤200-char title, priority 1..=5) returns typed `ApiError` implementing `IntoResponse` (`400`/`404` JSON `{"error": ...}`).
- **State/concurrency:** `Arc<RwLock<HashMap<u64, Task>>>` with `tokio::sync::RwLock` (guard never held across other awaits), `AtomicU64` for ids. For a persistent DB, use `sqlx`/`diesel` and transactions; for high write concurrency consider sharding/actor task with mpsc.
- **Graceful shutdown:** `axum::serve(...).with_graceful_shutdown(shutdown_signal())` using `tokio::signal::ctrl_c`; production would also handle SIGTERM, drain in-flight requests, and cancel background tasks.
- **Testing:** `tower::ServiceExt::oneshot` drives the `Router` directly (no socket/port, fast, deterministic) with `http_body_util::BodyExt::collect` to read JSON; `#[tokio::test]` for async tests.
- **Extensions for deeper practice:** error middleware/tracing, pagination/filtering (`/tasks?done=true`), API key auth middleware (`axum::middleware::from_fn`), SQLite persistence (`sqlx`), SSE/WebSocket notifications, OpenAPI (`utoipa`), rate limiting, Dockerfile, and load tests.
- **Dependencies:** `axum 0.8`, `serde`/`serde_json`, `tokio`; dev: `tower`, `http-body-util`.
