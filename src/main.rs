mod app;
mod config;
mod errors;
mod handler;
mod headers;
mod models;
mod router;
mod services;
mod state;
mod utils;

use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    dotenv().ok();
    app::start_app().await;
}
