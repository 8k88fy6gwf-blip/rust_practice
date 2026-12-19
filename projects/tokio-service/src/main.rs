//! Tokio mini key-value HTTP service.
//!
//! Run: `cargo run` (listens on 127.0.0.1:8080; override with `ADDR=...`).
//! Try:
//!   curl -X PUT --data 'hello' http://127.0.0.1:8080/kv/greeting
//!   curl http://127.0.0.1:8080/kv/greeting
//!   curl http://127.0.0.1:8080/keys
//!   curl -X DELETE http://127.0.0.1:8080/kv/greeting

use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio_service::{serve, KvStore};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let listener = TcpListener::bind(&addr).await?;
    println!("kv service listening on http://{}", listener.local_addr()?);

    let store = KvStore::new();
    let (tx, rx) = watch::channel(false);

    let signal_task = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = tx.send(true);
        }
    });

    serve(listener, store, rx).await?;
    signal_task.abort();
    println!("shutdown complete");
    Ok(())
}
