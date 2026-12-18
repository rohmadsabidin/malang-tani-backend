pub mod handler;
pub mod middleware;
pub mod model;
pub mod password;
pub mod token;

use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn public() -> Router<AppState> {
    Router::new().route("/auth/login", post(handler::login))
}

pub fn admin() -> Router<AppState> {
    Router::new().route("/auth/me", get(handler::me))
}
