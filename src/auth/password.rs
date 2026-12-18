use crate::error::AppError;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

/// Hash Argon2id (CPU berat: panggil lewat spawn_blocking di handler).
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn argon2_hash_dan_verifikasi() {
        let hash = hash_password("rahasia-123").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("rahasia-123", &hash));
        assert!(!verify_password("salah", &hash));
        assert!(!verify_password("x", "bukan-hash"));
    }
}
