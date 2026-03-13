use crate::errors::AppError;
use crate::headers::ClaimsHeader;
use crate::services::{
    create_room, get_room_by_link, get_rooms_for_owner, join_room, register_owner,
    verify_owner_credentials,
};
use crate::{
    models::{CreateOwner, CreateRoom, JoinRoomRequest, OwnerCredentials},
    state::SharedState,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;

pub async fn create_owner_handler(
    State(state): State<SharedState>,
    Json(payload): Json<CreateOwner>,
) -> impl IntoResponse {
    match register_owner(state, payload).await {
        Ok(owner) => (StatusCode::CREATED, Json(owner)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

pub async fn login_owner_handler(
    State(state): State<SharedState>,
    Json(payload): Json<OwnerCredentials>,
) -> impl IntoResponse {
    match verify_owner_credentials(state, payload).await {
        Ok(login_response) => (StatusCode::OK, Json(login_response)).into_response(),
        Err(e) => match e {
            AppError::Unauthorized(_) => (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": e.to_string()})),
            )
                .into_response(),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": e.to_string()})),
            )
                .into_response(),
        },
    }
}

pub async fn create_room_handler(
    State(state): State<SharedState>,
    claims: ClaimsHeader,
    Json(payload): Json<CreateRoom>,
) -> impl IntoResponse {
    // Get the owner ID from the token and convert it to a UUID
    let owner_id = claims.sub;
    let owner_id = match uuid::Uuid::parse_str(&owner_id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid owner ID in token"})),
            )
                .into_response();
        }
    };

    // Create the room and handle the response
    match create_room(state, payload, owner_id).await {
        Ok(room) => (StatusCode::CREATED, Json(room)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

pub async fn get_my_rooms_handler(
    State(state): State<SharedState>,
    claims: ClaimsHeader,
) -> impl IntoResponse {
    let owner_id = claims.sub;
    let owner_id = match uuid::Uuid::parse_str(&owner_id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "Invalid owner ID in token"})),
            )
                .into_response();
        }
    };

    match get_rooms_for_owner(state, owner_id).await {
        Ok(rooms_response) => (StatusCode::OK, Json(rooms_response)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        )
            .into_response(),
    }
}

pub async fn get_room_by_link_handler(
    State(state): State<SharedState>,
    Path(link): Path<String>,
) -> impl IntoResponse {
    match get_room_by_link(state, link).await {
        Ok(room) => (StatusCode::OK, Json(room)).into_response(),
        Err(e) => match e {
            AppError::NotFound(_) => {
                (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()}))).into_response()
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": e.to_string()})),
            )
                .into_response(),
        },
    }
}

pub async fn join_room_handler(
    State(state): State<SharedState>,
    Path(link): Path<String>,
    Json(payload): Json<JoinRoomRequest>,
) -> impl IntoResponse {
    match join_room(state, payload, link).await {
        Ok(voter) => (StatusCode::OK, Json(voter)).into_response(),
        Err(e) => match e {
            AppError::NotFound(_) => {
                (StatusCode::NOT_FOUND, Json(json!({"error": e.to_string()}))).into_response()
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": e.to_string()})),
            )
                .into_response(),
        },
    }
}
