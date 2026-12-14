use axum::{Router, routing::get, routing::post};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::handlers::auth;
use crate::handlers::health;
use crate::handlers::users;
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health)) //auth
        ////sign in
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me).put(auth::update_me))
        .route("/users", get(users::list).post(users::create))
        .route("/users/{id}", axum::routing::delete(users::delete));

    Router::new()
        .nest("/api", api)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
