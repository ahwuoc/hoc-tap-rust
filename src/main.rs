use permission_deep::{pool::config::init_db_pool, routes::app_routes};
use std::net::SocketAddr;
use tracing::info;
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    info!("Starting server...");
    let pool = init_db_pool().await;
    let app = app_routes(pool);
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    info!("Server started at http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
