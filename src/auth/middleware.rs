use super::{model::Claims, token::verify_token};
use crate::{error::AppError, state::AppState};
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, header, request::Parts},
    middleware::Next,
    response::Response,
};
use std::convert::Infallible;

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}

fn admin_claims(state: &AppState, headers: &HeaderMap) -> Result<Claims, AppError> {
    let token = bearer(headers).ok_or_else(|| AppError::Unauthorized("Token tidak ditemukan.".into()))?;
    let claims = verify_token(&state.jwt_secret, token)?;
    if claims.role != "admin" {
        return Err(AppError::Unauthorized("Token tidak valid atau kedaluwarsa.".into()));
    }
    Ok(claims)
}

/// Middleware untuk rute admin: wajib JWT valid, claims disimpan di extensions.
pub async fn require_admin(State(state): State<AppState>, mut req: Request, next: Next) -> Result<Response, AppError> {
    let claims = admin_claims(&state, req.headers())?;
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// Untuk rute publik yang menampilkan lebih banyak bila pemanggilnya admin.
pub struct MaybeAdmin(pub bool);

impl FromRequestParts<AppState> for MaybeAdmin {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Ok(MaybeAdmin(admin_claims(state, &parts.headers).is_ok()))
    }
}
