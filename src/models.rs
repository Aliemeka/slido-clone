use crate::{config::get_env_vars, errors::AppError, utils::generate_random_string};
use chrono::{DateTime, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

/// Emtities

#[derive(FromRow, Serialize)]
pub struct Owner {
    // Creates the room and can ask questions
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(FromRow, Serialize)]
pub struct Room {
    // Where people come to vote
    pub id: Uuid,
    pub name: String,
    pub link: String,
    pub room_owner: Uuid,
    pub created_at: DateTime<Utc>,
}

impl Room {
    pub fn new(name: String, room_owner: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            link: generate_random_string(6),
            room_owner,
            created_at: Utc::now(),
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct Question {
    // Represents a question asked in a room
    pub id: Uuid,
    pub number: i32,
    pub content: String,
    pub room_id: Uuid,
    pub author_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(FromRow, Serialize)]
pub struct Option {
    // Voting options for a question
    pub id: Uuid,
    pub number: i32,
    pub content: String,
    pub question_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(FromRow, Serialize)]
pub struct Voter {
    // Represents a user who votes on questions
    pub id: Uuid,
    pub name: String,
    pub room_id: Uuid,
    pub joined_at: DateTime<Utc>,
}

#[derive(FromRow, Serialize)]
pub struct Votes {
    // Represents a vote cast by a voter on a specific option for a question
    pub id: Uuid,
    pub question_id: Uuid,
    pub option_id: Uuid,
    pub voter_id: Uuid,
    pub created_at: DateTime<Utc>,
}

// Auth claims

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // Subject (user ID)
    pub exp: usize,  // Expiration time (as a timestamp)
}

impl Claims {
    pub fn new(id: String) -> Self {
        Claims {
            sub: id,
            exp: Utc::now().timestamp() as usize + (60 * 60 * 3), // Token valid for 3 hours
        } // Token valid for 3 hours
    }

    pub fn generate_token(&self) -> Result<String, AppError> {
        let header = Header::new(Algorithm::HS256);

        let secret_key = get_env_vars("SECRET_KEY".to_string())?;
        let encoding_key = EncodingKey::from_secret(secret_key.as_bytes());
        encode(&header, &self, &encoding_key)
            .map_err(|_| AppError::InternalServerError("Token generation failed".to_string()))
    }
}

// Data Transfer Objects (DTOs)

#[derive(Serialize, Deserialize)]
pub struct CreateOwner {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct OwnerResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub joined_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct OwnerCredentials {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct OwnerLoginResponse {
    pub token: String,
}

#[derive(Deserialize)]
pub struct CreateRoom {
    pub name: String,
}

#[derive(Serialize)]
pub struct RoomsListResponse {
    pub rooms: Vec<Room>,
}

#[derive(Deserialize)]
pub struct JoinRoomRequest {
    pub name: String,
}
