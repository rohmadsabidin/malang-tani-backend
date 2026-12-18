pub mod handler;
pub mod model;

use crate::state::AppState;
use axum::{
    Router,
    routing::{get, post, put},
};

pub fn public() -> Router<AppState> {
    Router::new()
        .route("/categories", get(handler::list))
        .route("/categories/{id}", get(handler::get_one))
}

pub fn admin() -> Router<AppState> {
    Router::new().route("/categories", post(handler::create)).route(
        "/categories/{id}",
        put(handler::update).patch(handler::update).delete(handler::remove),
    )
}
