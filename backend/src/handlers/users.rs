//teams and users, everyone can see their own teams but
//only admins can add or remove people
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use chrono::{DateTime, Utc};

use crate::auth::{AuthUser, hash_password};
use crate::error::{AppError, AppResult, one_of, require};
use crate::state::AppState;
use serde::{Deserialize, Serialize};

use sqlx::AssertSqlSafe;
#[derive(Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

pub const USER_COLUMNS: &str = "id, name, email, role, created_at";
#[derive(Deserialize)]
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: String,
}
//GET /api/users - to list all the users
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> AppResult<Json<Vec<User>>> {
    let users = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "SELECT {} FROM users ORDER BY name",
        USER_COLUMNS
    )))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(users))
}
//
//POST /api/users - to create a new user(only admins can do this )
pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<NewUser>,
) -> AppResult<(StatusCode, Json<User>)> {
    user.require_admin()?;

    require(&input.name, "Name")?;
    require(&input.email, "Email")?;
    one_of(&input.role, &["admin", "member"], "Role")?;
    if input.password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be atleast 8 characters".into(),
        ));
    }
    let password_hash = hash_password(&input.password)?;

    let created = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "INSERT INTO users(name, email, password_hash, role)\
VALUES($1,$2,$3,$4)
        RETURNING {USER_COLUMNS}
        "
    )))
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .bind(&password_hash)
    .bind(&input.role)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(created)))
}
//
//DELETE /api/users - to delete a user(only admins can do this)

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    user.require_admin()?;
    if id == user.id {
        return Err(AppError::BadRequest("You cannot delete yourself".into()));
    }
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("User not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}
