use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(String),
    Internal(String),
}

use serde_json::json;
pub type AppResult<T> = Result<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            // 400
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),

            // 401
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "please sign in".to_string()),

            // 403
            AppError::Forbidden => (StatusCode::FORBIDDEN, "you are not allowed".to_string()),

            // 404
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, format!("{msg} not found")),

            // 409
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),

            // 500
            AppError::Internal(msg) => {
                tracing::error!("internal error: {msg}");

                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong".to_string(),
                )
            }
        };

        (status, Json(json!({"error": message}))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            // row not found ->404
            sqlx::Error::RowNotFound => AppError::NotFound("Record"),
            //breaking UNIQUE rule 409
            // Unique violation -> 409
            sqlx::Error::Database(db) => {
                if db.is_unique_violation() {
                    return AppError::Conflict("Record already exists".to_string());
                }

                // Check violation -> 400
                if db.is_check_violation() {
                    return AppError::BadRequest("Invalid Input".to_string());
                }
                AppError::Internal(err.to_string())
            }
            //anything else is our problem: a 500
            _ => AppError::Internal(err.to_string()),
        }
    }
}
pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of: {}",
            allowed.join(",")
        )))
    }
}
pub fn require(value: &str, field: &str) -> AppResult<()> {
    if value.trim().is_empty() {
        Err(AppError::BadRequest(format!("{field} is required")))
    } else {
        Ok(())
    }
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn blank_text_rejected() {
        assert!(require(" ", "Name").is_err());
        assert!(require("Sarah", "Name").is_ok());
    }

    #[test]
    //only listed values should pass
    fn only_listed_values_pass() {
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Mary", &["Sarah", "John"], "Name").is_err());
    }
}
