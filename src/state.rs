use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// Hash Argon2 (19 MiB per hash) yang boleh berjalan bersamaan; lebih dari itu antre.
const HASH_SLOTS: usize = 2;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt_secret: Arc<str>,
    pub hash_slots: Arc<Semaphore>,
}

impl AppState {
    pub fn new(pool: PgPool, jwt_secret: &str) -> Self {
        Self {
            pool,
            jwt_secret: jwt_secret.into(),
            hash_slots: Arc::new(Semaphore::new(HASH_SLOTS)),
        }
    }
}
