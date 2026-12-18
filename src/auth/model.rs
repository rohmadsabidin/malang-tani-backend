use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Batas panjang isian login (dipakai juga untuk memvalidasi admin awal di config).
pub const MAX_USERNAME: usize = 100;
pub const MAX_PASSWORD: usize = 200;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(FromRow)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub name: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct UserView {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub role: String,
}

impl From<UserRow> for UserView {
    fn from(u: UserRow) -> Self {
        Self {
            id: u.id,
            username: u.username,
            name: u.name,
            role: u.role,
        }
    }
}

/// `access_token` (snake_case) sengaja dipertahankan: dibaca halaman login CMS.
#[derive(Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub user: UserView,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i64,
    pub username: String,
    pub role: String,
    pub exp: usize,
}
