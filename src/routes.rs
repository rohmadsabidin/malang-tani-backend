use crate::{auth, categories, error::AppError, orders, products, state::AppState};
use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, StatusCode, header},
    middleware::from_fn_with_state,
    response::IntoResponse,
    routing::get,
};
use serde_json::{Value, json};
use std::time::Duration;
use tower_http::{catch_panic::CatchPanicLayer, cors::CorsLayer, timeout::TimeoutLayer, trace::TraceLayer};

const MAX_BODY_BYTES: usize = 256 * 1024;
const REQUEST_TIMEOUT_SECS: u64 = 25;

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

/// CORS dengan daftar origin eksplisit (tanpa wildcard, karena `credentials` aktif).
pub fn cors(origins: &[String]) -> Result<CorsLayer, String> {
    let list = origins
        .iter()
        .map(|o| {
            o.parse::<HeaderValue>()
                .map_err(|_| format!("CORS_ORIGINS tidak valid: {o}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CorsLayer::new()
        .allow_origin(list)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_credentials(true))
}

/// Semua rute di bawah `/api`. Rute admin dibungkus `require_admin`; sisanya publik.
pub fn app(state: AppState, cors: CorsLayer) -> Router {
    let admin = Router::new()
        .merge(auth::admin())
        .merge(categories::admin())
        .merge(products::admin())
        .merge(orders::admin())
        .route_layer(from_fn_with_state(state.clone(), auth::middleware::require_admin));

    let public = Router::new()
        .route("/health", get(health))
        .merge(auth::public())
        .merge(categories::public())
        .merge(products::public())
        .merge(orders::public());

    Router::new()
        .nest("/api", public.merge(admin))
        .fallback(|| async { AppError::NotFound("Rute tidak ditemukan.".into()) })
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        // Request yang menggantung (mis. database lambat) dihentikan, bukan menahan memori selamanya.
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(REQUEST_TIMEOUT_SECS),
        ))
        // Panic di satu handler menjadi 500 JSON; proses dan koneksi lain tidak ikut mati.
        .layer(CatchPanicLayer::custom(|_| {
            AppError::Internal("panic di handler".into()).into_response()
        }))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
