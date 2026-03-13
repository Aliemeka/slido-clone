use axum::{
    Json, Router,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde_json::json;

use crate::handler::{
    create_owner_handler, create_room_handler, get_my_rooms_handler, get_room_by_link_handler,
    join_room_handler, login_owner_handler,
};
use crate::state::SharedState;

pub fn app_router(state: SharedState) -> Router {
    Router::new()
        .route("/", get(health_check_handler))
        .route("/owners", post(create_owner_handler))
        .route("/owners/me/rooms", get(get_my_rooms_handler))
        .route("/login", post(login_owner_handler))
        .route("/rooms", post(create_room_handler))
        .route("/rooms/{link}", get(get_room_by_link_handler))
        .route("/rooms/{link}/join", post(join_room_handler))
        .with_state(state)
}

// Test handler to check if the server is running
async fn health_check_handler() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "health": "ok" })))
}
