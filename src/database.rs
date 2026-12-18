use crate::auth::password::hash_password;
use crate::config::AdminSeed;
use crate::error::{AppError, AppResult};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        // Neon bisa tidur saat sepi; koneksi pertama boleh lambat.
        .acquire_timeout(Duration::from_secs(20))
        .connect(url)
        .await
}

/// Menjalankan `migrations/` (hanya penambahan, idempoten).
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Membuat admin pertama dari variabel lingkungan bila username belum ada. Tidak menimpa yang sudah ada.
pub async fn ensure_admin(pool: &PgPool, admin: &AdminSeed) -> AppResult<bool> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE username = $1)")
        .bind(&admin.username)
        .fetch_one(pool)
        .await?;
    if exists {
        return Ok(false);
    }
    let password = admin.password.clone();
    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))??;
    let res = sqlx::query(
        "INSERT INTO users (username, password_hash, name, role) VALUES ($1, $2, $3, 'admin') ON CONFLICT (username) DO NOTHING",
    )
    .bind(&admin.username)
    .bind(hash)
    .bind(&admin.name)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}
