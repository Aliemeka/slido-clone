mod app;
mod config;
mod errors;
mod models;
mod router;
mod state;

use dotenvy::dotenv;

#[tokio::main]
async fn main() {
    dotenv().ok();
    app::start_app().await;
}
