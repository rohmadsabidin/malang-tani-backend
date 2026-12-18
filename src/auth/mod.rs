pub mod handler;
pub mod middleware;
pub mod model;

use crate::error::AppError;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use model::{Claims, UserRow};

const TOKEN_TTL_SECS: u64 = 7 * 24 * 3600;

/// Hash Argon2id (CPU berat: panggil lewat spawn_blocking di handler).
/// Batas panjang isian login (dipakai juga untuk memvalidasi admin awal di config).
pub const MAX_USERNAME: usize = 100;
pub const MAX_PASSWORD: usize = 200;

pub fn hash_password(password: &str) -> Result<String, AppError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("hash password: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
        .unwrap_or(false)
}

/// Hash tiruan untuk menyamakan waktu respons saat username tidak ada (cegah enumerasi user).
pub fn dummy_hash() -> &'static str {
    static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HASH.get_or_init(|| hash_password("dummy-password-for-timing").unwrap_or_default())
}

pub fn sign_token(secret: &str, user: &UserRow) -> Result<String, AppError> {
    let now = u64::try_from(chrono::Utc::now().timestamp()).unwrap_or(0);
    let claims = Claims {
        sub: user.id,
        username: user.username.clone(),
        role: user.role.clone(),
        exp: usize::try_from(now + TOKEN_TTL_SECS).unwrap_or(usize::MAX),
    };
    let key = EncodingKey::from_secret(secret.as_bytes()).map_err(|e| AppError::Internal(format!("jwt key: {e}")))?;
    encode(&Header::new(Algorithm::HS256), &claims, &key).map_err(|e| AppError::Internal(format!("sign token: {e}")))
}

pub fn verify_token(secret: &str, token: &str) -> Result<Claims, AppError> {
    let invalid = || AppError::Unauthorized("Token tidak valid atau kedaluwarsa.".into());
    let key = DecodingKey::from_secret(secret.as_bytes()).map_err(|_| invalid())?;
    decode::<Claims>(token, &key, &Validation::new(Algorithm::HS256))
        .map(|data| data.claims)
        .map_err(|_| invalid())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn user() -> UserRow {
        UserRow {
            id: 7,
            username: "admin".into(),
            password_hash: String::new(),
            name: "A".into(),
            role: "admin".into(),
        }
    }

    #[test]
    fn argon2_hash_dan_verifikasi() {
        let hash = hash_password("rahasia-123").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("rahasia-123", &hash));
        assert!(!verify_password("salah", &hash));
        assert!(!verify_password("x", "bukan-hash"));
    }

    #[test]
    fn jwt_bolak_balik_dan_tolak_rahasia_lain() {
        let secret = "s".repeat(40);
        let token = sign_token(&secret, &user()).unwrap();
        let claims = verify_token(&secret, &token).unwrap();
        assert_eq!((claims.sub, claims.role.as_str()), (7, "admin"));
        assert!(verify_token(&"t".repeat(40), &token).is_err());
        assert!(verify_token(&secret, "sampah").is_err());
    }
}
