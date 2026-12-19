//! JSON Task API server (Axum + Serde + Tokio).
//!
//! Run: `cargo run` (listens on 127.0.0.1:3000; override with `ADDR`).
//! Example:
//!   curl -X POST localhost:3000/tasks -H 'content-type: application/json' \
//!        -d '{"title":"learn axum","priority":5}'
//!   curl localhost:3000/tasks
//!   curl -X PUT localhost:3000/tasks/1 -H 'content-type: application/json' \
//!        -d '{"done":true}'
//!   curl -X DELETE localhost:3000/tasks/1

use tokio::net::TcpListener;
use web_api::{app, AppState};

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    println!("\nshutdown signal received");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = TcpListener::bind(&addr).await?;
    println!("web-api listening on http://{}", listener.local_addr()?);

    axum::serve(listener, app(AppState::new()))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
