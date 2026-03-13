use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::prelude::FromRow;
use uuid::Uuid;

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
