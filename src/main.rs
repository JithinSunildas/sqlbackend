mod handlers;
mod models;
mod routes;

use sqlx::mysql::MySqlPoolOptions;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    println!("Spinning up the database pool...");
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("Failed to connect to MySQL. Is the database running?");

    let app = routes::build_router(pool);

    // Start the Axum server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Server is alive on http://{}", addr);

    // We bind a TCP listener to that port and feed it our router (app)
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
