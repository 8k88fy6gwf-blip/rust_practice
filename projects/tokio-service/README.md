# tokio-service — async key-value HTTP service (Tokio mini-project)

A no-framework Tokio TCP/HTTP service for practicing real async Rust: tasks, shared state, I/O, graceful shutdown, and integration tests. It demonstrates the async/Tokio concepts from [`../../interview/RUST_LANGUAGE_GUIDE.md`](../../interview/RUST_LANGUAGE_GUIDE.md).

## Endpoints

| Method | Path | Behavior |
|---|---|---|
| GET | `/health` | `ok` |
| GET | `/keys` | sorted keys, one per line |
| GET | `/kv/{key}` | value or 404 |
| PUT/POST | `/kv/{key}` | store body (plain text) |
| DELETE | `/kv/{key}` | delete key or 404 |

## Run & test

```bash
cd projects/tokio-service
cargo test
cargo run
# in another terminal:
curl -X PUT --data 'hello' http://127.0.0.1:8080/kv/greeting
curl http://127.0.0.1:8080/kv/greeting
curl http://127.0.0.1:8080/keys
curl -X DELETE http://127.0.0.1:8080/kv/greeting
```

## Architecture

```text
main (tokio::main multi-thread runtime)
 ├─ TcpListener::bind(ADDR default 127.0.0.1:8080)
 ├─ watch::channel(false) shutdown signal
 ├─ spawn ctrl_c task → tx.send(true)
 └─ serve(listener, KvStore, shutdown_rx)
        loop:
          select! {
            shutdown.changed() → break
            listener.accept()  → tokio::spawn(handle_connection(stream, store.clone()))
          }
handle_connection:
   read headers+Content-Length body asynchronously
   parse_request → route(KvStore) → write response / close
KvStore = Arc<RwLock<HashMap<String, String>>> (std::sync::RwLock; lock never held across .await)
```

## Interview talking points / extensions

- **Why `tokio::spawn`?** Each connection is an independent task; the runtime multiplexes thousands on few OS threads using epoll/kqueue; `Send + 'static` required on multi-thread runtime (store is `Arc<RwLock<...>>`, which is Send+Sync).
- **Cancellation/shutdown:** `tokio::select!` races `accept` against the watch channel; in-flight spawned connections finish independently (for strict graceful drain, track a `JoinSet` and await remaining tasks).
- **Don't block the runtime:** `std::sync::RwLock` is fine here because guards are not held across `.await` and critical sections are tiny; for long work use `spawn_blocking`, `tokio::sync::RwLock`/`Mutex` if held across awaits, bounded `tokio::sync::mpsc` for backpressure.
- **Error handling:** `serve` returns `io::Result`; connection errors logged inside task; `?` in main. A production version would return structured `Result`, timeouts (`tokio::time::timeout`), request size limits, and use `axum`/`hyper`.
- **Extensions to practice:** TTL/expiry (`HashMap<String,(String,Instant)>` + periodic cleanup task), JSON responses (manual escape or `serde_json`), persistence to file, `/stats` request counter (`AtomicUsize`), request body size cap, multiple concurrent clients, `tokio::sync::broadcast` pub/sub, `watch`-based config reload, integration test sending malformed requests.
- **Dependencies:** only `tokio` (no web framework/serde) to keep focus on async runtime fundamentals; adding `serde`/`axum` is the natural next production step.
