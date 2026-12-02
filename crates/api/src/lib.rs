//! HTTP ingest for robot telemetry: robots POST JSON frames, operators read
//! a summary.

pub mod tuning;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use telemetry::TelemetryFrame;

#[derive(Default)]
struct Store {
    frames: u64,
    last: Option<TelemetryFrame>,
}

#[derive(Clone, Default)]
pub struct AppState(Arc<Mutex<Store>>);

#[derive(Debug, Serialize, serde::Deserialize, PartialEq)]
pub struct Summary {
    pub frames: u64,
    pub last_timestamp_us: Option<u64>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/telemetry", post(ingest))
        .route("/summary", get(summary))
        .layer(DefaultBodyLimit::max(tuning::MAX_BODY_BYTES))
        .with_state(state)
}

async fn ingest(State(state): State<AppState>, body: String) -> Result<StatusCode, (StatusCode, String)> {
    let frame = telemetry::from_json(&body).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    tracing::debug!(timestamp_us = frame.timestamp_us, "frame received");
    let mut store = state.0.lock().unwrap();
    store.frames += 1;
    store.last = Some(frame);
    Ok(StatusCode::ACCEPTED)
}

async fn summary(State(state): State<AppState>) -> Json<Summary> {
    let store = state.0.lock().unwrap();
    Json(Summary { frames: store.frames, last_timestamp_us: store.last.as_ref().map(|f| f.timestamp_us) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    async fn call(app: Router, req: Request<Body>) -> (StatusCode, Vec<u8>) {
        let resp = app.oneshot(req).await.unwrap();
        let status = resp.status();
        (status, to_bytes(resp.into_body(), usize::MAX).await.unwrap().to_vec())
    }

    #[tokio::test]
    async fn health() {
        let (status, body) = call(router(AppState::default()), Request::get("/healthz").body(Body::empty()).unwrap()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, b"ok");
    }

    #[tokio::test]
    async fn ingest_then_summary() {
        let state = AppState::default();
        let frame = r#"{"timestamp_us":42,"pose":{"x":1.0,"y":2.0,"theta":0.0},"joints":[]}"#;
        let (status, _) = call(router(state.clone()), Request::post("/telemetry").body(Body::from(frame)).unwrap()).await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let (status, body) = call(router(state), Request::get("/summary").body(Body::empty()).unwrap()).await;
        assert_eq!(status, StatusCode::OK);
        let summary: Summary = serde_json::from_slice(&body).unwrap();
        assert_eq!(summary, Summary { frames: 1, last_timestamp_us: Some(42) });
    }

    #[tokio::test]
    async fn rejects_bad_json() {
        let (status, _) = call(router(AppState::default()), Request::post("/telemetry").body(Body::from("nope")).unwrap()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
}
