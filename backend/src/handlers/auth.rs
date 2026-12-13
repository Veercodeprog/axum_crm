//
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::auth::{AuthUser, create_token, hash_password, verify_password};
use crate::error::{AppError, AppResult, require};
use crate::handlers::users::{USER_COLUMNS, User};
use crate::state::AppState;
use sqlx::AssertSqlSafe;

#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}
//send as json
#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}

//Fill in from a database row
#[derive(sqlx::FromRow)]
struct UserWithHash {
    id: i64,
    role: String,
    password_hash: String,
}

//POST  /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> AppResult<Json<LoginResponse>> {
    let email = input.email.trim().to_lowercase();
    let found = sqlx::query_as::<_, UserWithHash>(
        "SELECT id, role, password_hash FROM users WHERE email= $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

let found= match found {
        Some(u) if verify_password(&input.password,&u.password_hash) => u,
        _ => return Err(AppError::BadRequest("Incorrect email or password".into()))
};


    let token = create_token(found.id. &found.role, &state.jwt_secret)?;
    let user = find_user(&state, found.id).await?;
    Ok(Json(LoginResponse{token, user}))
}
//GET /api/auth/me
pub async fn me(State(state): State<AppState>, user:AuthUser) -> AppResult<Json<User>>{
    Ok(Json(find_user(&state, user.id).await?))
}

#[derive(Deserialize)]
pub struct UpdateMeInput{
    pub name: String,
}
//PUT /api/auth/me
//
pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<UpdateMeInput>,
)-> AppResult<Json<User>>{
require(&input.name,"Name")?;
    let updated= sqlx::query_as::<_,User>(AssertSqlSafe(format!(
    "UPDATE users SET name =$1 WHERE id =$2 RETURNING {USER_COLUMNS}"
))).bind(input.name.trim())
            .bind(user.id)
            .fetch_one(&state.db)
            .await?;
    Ok(Json(updated))
}
#[derive(Deserialize)]
pub struct ChangePasswordInput{
    pub current_password:String,
    pub new_password: String
}

//PUT /api/auth/password
