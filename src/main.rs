#![forbid(unsafe_code)]

/// SQL dinamis di proyek ini hanya disusun dari konstanta (kolom/SELECT), tidak pernah dari input pengguna.
macro_rules! sql {
    ($($t:tt)*) => {
        sqlx::AssertSqlSafe(format!($($t)*))
    };
}

mod auth;
mod categories;
mod config;
mod database;
mod error;
mod orders;
mod products;
mod util;

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, header},
    middleware::from_fn_with_state,
    routing::{get, post},
};
use axum::{http::StatusCode, response::IntoResponse};
use config::Config;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Duration;
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt_secret: Arc<str>,
    /// Membatasi hashing Argon2 (19 MiB/hash) yang berjalan bersamaan.
    pub hash_slots: Arc<tokio::sync::Semaphore>,
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

fn cors(origins: &[String]) -> Result<CorsLayer, String> {
    let list = origins
        .iter()
        .map(|o| {
            o.parse::<HeaderValue>()
                .map_err(|_| format!("CORS_ORIGINS tidak valid: {o}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CorsLayer::new()
        .allow_origin(list)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_credentials(true))
}

fn app(state: AppState, cors: CorsLayer) -> Router {
    let admin = Router::new()
        .route("/auth/me", get(auth::handler::me))
        .merge(categories::admin())
        .merge(products::admin())
        .merge(orders::admin())
        .route_layer(from_fn_with_state(state.clone(), auth::middleware::require_admin));

    let public = Router::new()
        .route("/health", get(health))
        .route("/auth/login", post(auth::handler::login))
        .merge(categories::public())
        .merge(products::public())
        .merge(orders::public());

    Router::new()
        .nest("/api", public.merge(admin))
        .fallback(|| async { error::AppError::NotFound("Rute tidak ditemukan.".into()) })
        .layer(DefaultBodyLimit::max(256 * 1024))
        // Request yang menggantung (mis. database lambat) dihentikan, bukan menahan memori selamanya.
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(25),
        ))
        // Panic di satu handler menjadi 500 JSON; proses dan koneksi lain tidak ikut mati.
        .layer(CatchPanicLayer::custom(|_| {
            error::AppError::Internal("panic di handler".into()).into_response()
        }))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn shutdown_signal() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.ok() };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // .env opsional (di Cloud Run memakai variabel lingkungan), tapi salah format harus terlihat.
    if let Err(e) = dotenvy::dotenv()
        && !e.not_found()
    {
        return Err(format!(".env tidak bisa dibaca: {e}").into());
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let mut cfg = Config::from_env()?;
    let cors = cors(&cfg.cors_origins)?;
    // Hash tiruan untuk login dibuat sekarang, bukan saat permintaan pertama (menyamakan waktu respons).
    if tokio::task::spawn_blocking(|| auth::dummy_hash().is_empty()).await? {
        return Err("hash tiruan login gagal dibuat".into());
    }
    let pool = database::connect(&cfg.database_url)
        .await
        .map_err(|e| format!("koneksi database gagal: {e}"))?;
    database::migrate(&pool)
        .await
        .map_err(|e| format!("migrasi gagal: {e}"))?;
    if let Some(admin) = &cfg.admin
        && database::ensure_admin(&pool, admin)
            .await
            .map_err(|e| format!("admin awal gagal dibuat: {e}"))?
    {
        tracing::info!("admin '{}' dibuat", admin.username);
    }
    // Salinan kata sandi admin di Config dibuang (variabel lingkungan prosesnya tetap ada; lihat docs/deploy-cloud-run.md).
    cfg.admin = None;

    let state = AppState {
        pool,
        jwt_secret: cfg.jwt_secret.as_str().into(),
        hash_slots: Arc::new(tokio::sync::Semaphore::new(2)),
    };
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    tracing::info!("API Malang Tani berjalan di http://0.0.0.0:{}/api", cfg.port);
    axum::serve(listener, app(state, cors))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
