use bcrypt::{DEFAULT_COST, hash, verify};
use rand::{RngExt, distr::Alphanumeric, rng};

use crate::errors::AppError;

pub fn hash_password(password: String) -> Result<String, AppError> {
    hash(password, DEFAULT_COST).map_err(|e| AppError::InternalServerError(e.to_string()))
}

pub fn verify_password(password: String, password_hash: String) -> Result<bool, AppError> {
    verify(password, &password_hash).map_err(|e| AppError::InternalServerError(e.to_string()))
}

pub fn generate_random_string(length: usize) -> String {
    let mut rng = rng();
    (0..length)
        .map(|_| rng.sample(Alphanumeric) as char)
        .collect()
}
