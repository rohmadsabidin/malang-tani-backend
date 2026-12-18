pub mod handler;
pub mod model;

use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post, put},
};

pub fn public() -> Router<AppState> {
    Router::new()
        .route("/products", get(handler::list))
        .route("/products/slug/{slug}", get(handler::get_by_slug))
        .route("/products/{id}", get(handler::get_one))
}

pub fn admin() -> Router<AppState> {
    Router::new().route("/products", post(handler::create)).route(
        "/products/{id}",
        put(handler::update).patch(handler::update).delete(handler::remove),
    )
}
