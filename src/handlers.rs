use axum::extract::{Json, State};
use serde_json::{Value, json};
use sqlx::MySqlPool;

use crate::models::UserSubmission;

// We'll flesh this out next
pub async fn login() -> Json<Value> {
    Json(json!({
        "status": "pending",
        "message": "Login logic coming soon"
    }))
}

pub async fn signup(
    State(pool): State<MySqlPool>,
    Json(payload): Json<UserSubmission>,
) -> Json<Value> {
    let result = sqlx::query!(
        r#"
        INSERT INTO users (mail, password, last_login_time)
        VALUES (?, ?, NOW())
        "#,
        payload.mail,
        payload.password
    )
    .execute(&pool)
    .await;

    match result {
        Ok(_) => Json(json!({
            "status": "success",
            "message": format!("Success, {} was added to the database.", payload.mail)
        })),
        Err(e) => Json(json!({
            "status": "error",
            "message": format!("Database issues: {}", e)
        })),
    }
}

pub async fn welcome(
    State(pool): State<MySqlPool>,
    Json(payload): Json<UserSubmission>,
) -> Json<Value> {
    let result = sqlx::query!(
        "SELECT last_login_time FROM users WHERE mail = ?",
        payload.mail
    )
    .fetch_optional(&pool)
    .await;

    match result {
        Ok(Some(record)) => Json(json!({
            "status": "success",
            "message": format!("Welcome page for {}", payload.mail),
            // record.last_login_time gets pulled straight from the db row
            "last_login_time": record.last_login_time
        })),
        Ok(None) => Json(json!({
            "status": "error",
            "message": "User not found."
        })),
        Err(e) => Json(json!({
            "status": "error",
            "message": format!("Database failed fetching user: {}", e)
        })),
    }
}
