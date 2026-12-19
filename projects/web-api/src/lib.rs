//! Deeper async/web project: JSON task API with Axum + Serde + Tokio.
//!
//! Endpoints:
//!   GET    /health           -> {"status":"ok"}
//!   GET    /tasks            -> list of tasks (sorted by id)
//!   POST   /tasks            -> create {"title": "...", "priority": 1..=5 (optional)}
//!   GET    /tasks/{id}       -> get one task
//!   PUT    /tasks/{id}       -> partial update {"title"?, "done"?, "priority"?}
//!   DELETE /tasks/{id}       -> 204 No Content
//!
//! Demonstrates: axum Router/extractors/state, serde derive + validation,
//! JSON error responses via IntoResponse, tokio::sync::RwLock (lock not held
//! across awaits), graceful shutdown, and router-level integration tests
//! with tower::ServiceExt::oneshot.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub priority: u8,
}

#[derive(Debug, Deserialize)]
pub struct CreateTask {
    pub title: String,
    #[serde(default)]
    pub priority: Option<u8>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub done: Option<bool>,
    pub priority: Option<u8>,
}

#[derive(Clone)]
pub struct AppState {
    tasks: Arc<RwLock<HashMap<u64, Task>>>,
    next_id: Arc<AtomicU64>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(AtomicU64::new(1)),
        }
    }
}

#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    NotFound(u64),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::NotFound(id) => (StatusCode::NOT_FOUND, format!("task {id} not found")),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

fn validate_title(title: &str) -> Result<String, ApiError> {
    let t = title.trim();
    if t.is_empty() {
        return Err(ApiError::BadRequest("title must not be empty".into()));
    }
    if t.chars().count() > 200 {
        return Err(ApiError::BadRequest(
            "title too long (max 200 chars)".into(),
        ));
    }
    Ok(t.to_string())
}

fn validate_priority(p: u8) -> Result<u8, ApiError> {
    if (1..=5).contains(&p) {
        Ok(p)
    } else {
        Err(ApiError::BadRequest(format!(
            "priority {p} out of range 1..=5"
        )))
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

async fn list_tasks(State(state): State<AppState>) -> Json<Vec<Task>> {
    let guard = state.tasks.read().await;
    let mut tasks: Vec<Task> = guard.values().cloned().collect();
    tasks.sort_by_key(|t| t.id);
    Json(tasks)
}

async fn create_task(
    State(state): State<AppState>,
    Json(body): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let title = validate_title(&body.title)?;
    let priority = validate_priority(body.priority.unwrap_or(3))?;
    let id = state.next_id.fetch_add(1, Ordering::Relaxed);
    let task = Task {
        id,
        title,
        done: false,
        priority,
    };
    state.tasks.write().await.insert(id, task.clone());
    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Task>, ApiError> {
    state
        .tasks
        .read()
        .await
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(ApiError::NotFound(id))
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(body): Json<UpdateTask>,
) -> Result<Json<Task>, ApiError> {
    let mut guard = state.tasks.write().await;
    let task = guard.get_mut(&id).ok_or(ApiError::NotFound(id))?;
    if let Some(title) = body.title {
        task.title = validate_title(&title)?;
    }
    if let Some(done) = body.done {
        task.done = done;
    }
    if let Some(priority) = body.priority {
        task.priority = validate_priority(priority)?;
    }
    Ok(Json(task.clone()))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, ApiError> {
    if state.tasks.write().await.remove(&id).is_some() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound(id))
    }
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).put(update_task).delete(delete_task),
        )
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn body_json(res: Response) -> serde_json::Value {
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn request(method: Method, uri: &str, body: Option<&str>) -> Request<Body> {
        let mut builder = Request::builder().method(method).uri(uri);
        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }
        builder
            .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
            .unwrap()
    }

    #[tokio::test]
    async fn crud_flow_and_errors() {
        let app = app(AppState::new());

        // health
        let res = app
            .clone()
            .oneshot(request(Method::GET, "/health", None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_json(res).await["status"], "ok");

        // create
        let res = app
            .clone()
            .oneshot(request(
                Method::POST,
                "/tasks",
                Some(r#"{"title":"write tests","priority":5}"#),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        let created = body_json(res).await;
        assert_eq!(created["id"], 1);
        assert_eq!(created["title"], "write tests");
        assert_eq!(created["priority"], 5);

        // validation error
        let res = app
            .clone()
            .oneshot(request(Method::POST, "/tasks", Some(r#"{"title":"  "}"#)))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        assert!(body_json(res).await["error"]
            .as_str()
            .unwrap()
            .contains("title"));

        // list + get
        let res = app
            .clone()
            .oneshot(request(Method::GET, "/tasks", None))
            .await
            .unwrap();
        let list = body_json(res).await;
        assert_eq!(list.as_array().unwrap().len(), 1);
        let res = app
            .clone()
            .oneshot(request(Method::GET, "/tasks/1", None))
            .await
            .unwrap();
        assert_eq!(body_json(res).await["title"], "write tests");

        // update
        let res = app
            .clone()
            .oneshot(request(
                Method::PUT,
                "/tasks/1",
                Some(r#"{"done":true,"priority":2}"#),
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let updated = body_json(res).await;
        assert_eq!(updated["done"], true);
        assert_eq!(updated["priority"], 2);

        // delete then 404
        let res = app
            .clone()
            .oneshot(request(Method::DELETE, "/tasks/1", None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let res = app
            .clone()
            .oneshot(request(Method::GET, "/tasks/1", None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}
