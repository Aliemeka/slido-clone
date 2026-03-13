use crate::errors::AppError;

pub struct AppConfig {
    pub database_url: String,
    pub server_port: u32,
    pub server_host: String,
}

impl AppConfig {
    pub fn get_env() -> Result<Self, AppError> {
        let database_url = get_env_vars("DATABASE_URL".to_string())?;
        let server_port = get_env_vars("SERVER_PORT".to_string())
            .or_else(|_| Ok("8888".to_string()))?
            .parse::<u32>()
            .map_err(|_| {
                AppError::UnProcessableEntity("SERVER_PORT".to_string(), "Invalid u32".to_string())
            })?;
        let server_host =
            get_env_vars("SERVER_HOST".to_string()).or_else(|_| Ok("127.0.0.1".to_string()))?;

        Ok(AppConfig {
            database_url,
            server_port,
            server_host,
        })
    }
}

pub fn get_env_vars(key: String) -> Result<String, AppError> {
    std::env::var(&key).map_err(|_| AppError::MissingEnvVar(key))
}
