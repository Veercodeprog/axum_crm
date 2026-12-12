//
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::auth::{AuthUser, create_token, hash_password, verify_password};
use crate::error::{AppError, AppResult, require};
use crate::handlers::users::{USER_COLUMNS, User};
use crate::state::AppState;
use sqlx::AssertSqlSafe;
