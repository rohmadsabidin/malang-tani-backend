use super::{
    model::{Claims, LoginRequest, LoginResponse, MAX_PASSWORD, MAX_USERNAME, UserRow, UserView},
    password::{dummy_hash, verify_password},
    token::sign_token,
};
use crate::{
    error::{AppError, AppResult},
    state::AppState,
    util::ApiJson,
};
use axum::{Extension, Json, extract::State};
use std::time::Duration;

const SALAH: &str = "Username atau password salah.";

pub async fn login(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    // Batas masuk akal: mencegah hashing/pencarian atas isian sebesar body (256 KB).
    if req.username.chars().count() > MAX_USERNAME || req.password.chars().count() > MAX_PASSWORD {
        return Err(AppError::Unauthorized(SALAH.into()));
    }
    let user: Option<UserRow> =
        sqlx::query_as("SELECT id, username, password_hash, name, role FROM users WHERE username = $1")
            .bind(req.username.trim())
            .fetch_optional(&state.pool)
            .await?;
    // Argon2 selalu dijalankan (juga untuk username tak dikenal) agar waktu respons sama,
    // dan dibatasi 2 sekaligus supaya login paralel tidak menghabiskan memori.
    let known_hash = user.as_ref().map(|u| u.password_hash.clone());
    let permit = tokio::time::timeout(Duration::from_secs(5), state.hash_slots.clone().acquire_owned())
        .await
        .map_err(|_| AppError::TooBusy("Server sedang sibuk, coba lagi sebentar.".into()))?
        .map_err(|e| AppError::Internal(e.to_string()))?;
    // Permit ikut ke thread hash: bila klien memutus koneksi, hash yang sudah jalan tetap menahan slotnya
    // sampai selesai, sehingga batas 2 hash bersamaan tidak bisa dilewati lewat pembatalan request.
    let ok = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        match known_hash {
            Some(hash) => verify_password(&req.password, &hash),
            None => {
                verify_password(&req.password, dummy_hash());
                false
            }
        }
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    let user = match user {
        Some(u) if ok => u,
        _ => return Err(AppError::Unauthorized(SALAH.into())),
    };

    let access_token = sign_token(&state.jwt_secret, &user)?;
    Ok(Json(LoginResponse {
        access_token,
        user: user.into(),
    }))
}

pub async fn me(State(state): State<AppState>, Extension(claims): Extension<Claims>) -> AppResult<Json<UserView>> {
    let user: Option<UserRow> =
        sqlx::query_as("SELECT id, username, password_hash, name, role FROM users WHERE id = $1")
            .bind(claims.sub)
            .fetch_optional(&state.pool)
            .await?;
    user.map(|u| Json(u.into()))
        .ok_or_else(|| AppError::Unauthorized("Akun tidak ditemukan.".into()))
}
