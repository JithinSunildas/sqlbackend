use axum::{Router, routing::post};
use sqlx::MySqlPool;
use tower_http::cors::CorsLayer;

use crate::handlers::{login, signup, welcome};

pub fn build_router(pool: MySqlPool) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/signup", post(signup))
        .route("/welcome", post(welcome))
        .layer(CorsLayer::permissive())
        .with_state(pool)
}
