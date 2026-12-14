//startup order read config -> connect to Postgres -> run migrations
//create tje first admin(if needed ) -> serve http

mod config;
// a pool is something that keeps few db connections open and share them
mod auth;
mod error;
mod handlers;
mod routes;
mod state;
use crate::config::Config;
use crate::state::AppState;

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;
#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env();
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database");
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");
    tracing::info!("database is ready");
    auth::create_first_admin(&db, &config)
        .await
        .expect("Failed to create first admin");
    let state = AppState {
        db,
        jwt_secret: config.jwt_secret.clone(),
    };
    let app = routes::router(state);
    let address = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("could not bind to port");
    tracing::info!("listening on {}", address);

    axum::serve(listener, app).await.expect("could not serve");
}
