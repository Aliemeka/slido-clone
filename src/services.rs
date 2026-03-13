use crate::errors::AppError;
use crate::models::{
    Claims, CreateOwner, CreateRoom, JoinRoomRequest, Owner, OwnerCredentials, OwnerLoginResponse,
    OwnerResponse, Room, RoomsListResponse, Voter,
};
use crate::state::SharedState;
use crate::utils::{hash_password, verify_password};
use chrono;
use sqlx;
use uuid::Uuid;

pub async fn register_owner(
    state: SharedState,
    payload: CreateOwner,
) -> Result<OwnerResponse, AppError> {
    let hashed_password = hash_password(payload.password)?;
    let owner_state = Owner {
        id: uuid::Uuid::new_v4(),
        name: payload.name,
        email: payload.email,
        password_hash: hashed_password,
        joined_at: chrono::Utc::now(),
    };

    // Insert the new owner into the database
    sqlx::query("INSERT INTO owners (id, name, email, password_hash, joined_at) VALUES ($1, $2, $3, $4, $5)")
        .bind(owner_state.id)
        .bind(&owner_state.name)
        .bind(&owner_state.email)
        .bind(&owner_state.password_hash)
        .bind(&owner_state.joined_at)
        .execute(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(OwnerResponse {
        id: owner_state.id,
        name: owner_state.name,
        email: owner_state.email,
        joined_at: owner_state.joined_at,
    })
}

// Returns JWT token if credentials are valid, otherwise returns an error
pub async fn verify_owner_credentials(
    state: SharedState,
    credentials: OwnerCredentials,
) -> Result<OwnerLoginResponse, AppError> {
    // Step 1: Fetch the owner by email
    let owner = sqlx::query_as::<_, Owner>("SELECT * FROM owners WHERE email = $1")
        .bind(&credentials.email)
        .fetch_one(&state.db_pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                AppError::Unauthorized("Invalid email or password".to_string())
            }
            _ => AppError::DatabaseError(e.to_string()),
        })?;

    // Step 2: Verify the password
    let is_valid = verify_password(credentials.password, owner.password_hash.clone())?;
    if !is_valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    // Step 3: Return the owner if credentials are valid
    let claims = Claims::new(owner.id.to_string());
    let token = claims.generate_token()?;
    Ok(OwnerLoginResponse { token })
}

pub async fn create_room(
    state: SharedState,
    payload: CreateRoom,
    owner_id: Uuid,
) -> Result<Room, AppError> {
    let room = Room::new(payload.name, owner_id);

    sqlx::query(
        "INSERT INTO rooms (id, name, link, room_owner, created_at) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(room.id)
    .bind(&room.name)
    .bind(&room.link)
    .bind(room.room_owner)
    .bind(room.created_at)
    .execute(&state.db_pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(room)
}

// Get all my rooms, gets rooms for specific owner
pub async fn get_rooms_for_owner(
    state: SharedState,
    owner_id: Uuid,
) -> Result<RoomsListResponse, AppError> {
    let rooms = sqlx::query_as::<_, Room>("SELECT * FROM rooms WHERE room_owner = $1")
        .bind(owner_id)
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(RoomsListResponse { rooms })
}

// Get room by link
pub async fn get_room_by_link(state: SharedState, link: String) -> Result<Room, AppError> {
    let room = sqlx::query_as::<_, Room>("SELECT * FROM rooms WHERE link = $1")
        .bind(link)
        .fetch_one(&state.db_pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("Room not found".to_string()),
            _ => AppError::DatabaseError(e.to_string()),
        })?;
    Ok(room)
}

pub async fn join_room(
    state: SharedState,
    payload: JoinRoomRequest,
    room_link: String,
) -> Result<Voter, AppError> {
    let room = get_room_by_link(state.clone(), room_link).await?;

    let voter = Voter {
        id: Uuid::new_v4(),
        name: payload.name,
        room_id: room.id,
        joined_at: chrono::Utc::now(),
    };

    sqlx::query("INSERT INTO voters (id, name, room_id, joined_at) VALUES ($1, $2, $3, $4)")
        .bind(voter.id)
        .bind(&voter.name)
        .bind(voter.room_id)
        .bind(voter.joined_at)
        .execute(&state.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(voter)
}
