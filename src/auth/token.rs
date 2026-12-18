use super::model::{Claims, UserRow};
use crate::error::AppError;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};

const TOKEN_TTL_SECS: u64 = 7 * 24 * 3600;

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
    fn jwt_bolak_balik_dan_tolak_rahasia_lain() {
        let secret = "s".repeat(40);
        let token = sign_token(&secret, &user()).unwrap();
        let claims = verify_token(&secret, &token).unwrap();
        assert_eq!((claims.sub, claims.role.as_str()), (7, "admin"));
        assert!(verify_token(&"t".repeat(40), &token).is_err());
        assert!(verify_token(&secret, "sampah").is_err());
    }
}
