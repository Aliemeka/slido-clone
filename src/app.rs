use crate::{
    config::AppConfig,
    router::app_router,
    state::{AppState, SharedState, connect_db},
};
use axum::serve;
use tokio::net::TcpListener;

pub async fn start_app() {
    let app_config = AppConfig::get_env().expect("Failed to load app configuration");
    let db_pool = connect_db(&app_config.database_url)
        .await
        .expect("Failed to connect to database");
    let app_state = SharedState::new(AppState::new(db_pool));

    let router = app_router(app_state);

    let addr = format!("{}:{}", app_config.server_host, app_config.server_port);
    println!("Starting server at http://{}", addr);
    let listener = TcpListener::bind(&addr).await.unwrap();

    serve(listener, router).await.unwrap();
}
