pub mod handler;
pub mod model;

use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post, put},
};

/// Pengunjung tanpa login boleh membuat pesanan.
pub fn public() -> Router<AppState> {
    Router::new().route("/orders", post(handler::create))
}

pub fn admin() -> Router<AppState> {
    Router::new()
        .route("/orders", get(handler::list))
        .route("/orders/{id}", get(handler::get_one))
        .route(
            "/orders/{id}/status",
            put(handler::update_status).patch(handler::update_status),
        )
}
