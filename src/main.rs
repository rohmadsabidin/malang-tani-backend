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
mod routes;
mod state;
mod util;

use config::Config;
use state::AppState;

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
    let cors = routes::cors(&cfg.cors_origins)?;
    // Hash tiruan untuk login dibuat sekarang, bukan saat permintaan pertama (menyamakan waktu respons).
    if tokio::task::spawn_blocking(|| auth::password::dummy_hash().is_empty()).await? {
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

    let state = AppState::new(pool, &cfg.jwt_secret);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    tracing::info!("API Malang Tani berjalan di http://0.0.0.0:{}/api", cfg.port);
    axum::serve(listener, routes::app(state, cors))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
