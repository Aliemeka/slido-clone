use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use serde_json::json;

use crate::state::SharedState;

pub fn app_router(state: SharedState) -> Router {
    Router::new()
        .route("/", get(health_check_handler))
        .with_state(state)
}

async fn health_check_handler() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "health": "ok" })))
}
