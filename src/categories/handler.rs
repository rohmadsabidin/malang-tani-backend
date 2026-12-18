use super::model::{Category, CreateCategory, UpdateCategory};
use crate::{
    error::{AppError, AppResult},
    state::AppState,
    util::{ApiJson, ApiPath, opt_len, require_len, slugify},
};
use axum::{Json, extract::State, http::StatusCode};

const COLS: &str = "id, name, slug, description";

fn not_found(id: i32) -> AppError {
    AppError::NotFound(format!("Kategori #{id} tidak ditemukan."))
}

pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Category>>> {
    let rows = sqlx::query_as(sql!("SELECT {COLS} FROM categories ORDER BY id"))
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(rows))
}

pub async fn get_one(State(state): State<AppState>, ApiPath(id): ApiPath<i32>) -> AppResult<Json<Category>> {
    sqlx::query_as(sql!("SELECT {COLS} FROM categories WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .map(Json)
        .ok_or_else(|| not_found(id))
}

pub async fn create(
    State(state): State<AppState>,
    ApiJson(dto): ApiJson<CreateCategory>,
) -> AppResult<(StatusCode, Json<Category>)> {
    let name = require_len("Nama kategori", &dto.name, 1, 100)?;
    let description = opt_len("Keterangan", dto.description, 255)?;
    let slug = slugify(&name);
    if slug.is_empty() {
        return Err(AppError::BadRequest("Nama kategori tidak valid.".into()));
    }
    let row: Category = sqlx::query_as(sql!(
        "INSERT INTO categories (name, slug, description) VALUES ($1, $2, $3) RETURNING {COLS}"
    ))
    .bind(name)
    .bind(slug)
    .bind(description)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}

/// Slug sengaja tidak berubah saat nama diubah, supaya tautan filter produk tidak putus.
pub async fn update(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i32>,
    ApiJson(dto): ApiJson<UpdateCategory>,
) -> AppResult<Json<Category>> {
    let name = dto.name.map(|n| require_len("Nama kategori", &n, 1, 100)).transpose()?;
    let description = opt_len("Keterangan", dto.description, 255)?;
    sqlx::query_as(sql!(
        "UPDATE categories SET name = COALESCE($2, name), description = COALESCE($3, description) \
         WHERE id = $1 RETURNING {COLS}"
    ))
    .bind(id)
    .bind(name)
    .bind(description)
    .fetch_optional(&state.pool)
    .await?
    .map(Json)
    .ok_or_else(|| not_found(id))
}

pub async fn remove(State(state): State<AppState>, ApiPath(id): ApiPath<i32>) -> AppResult<StatusCode> {
    let res = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|e| match AppError::from(e) {
            AppError::Conflict(_) => AppError::Conflict("Kategori masih dipakai produk.".into()),
            other => other,
        })?;
    if res.rows_affected() == 0 {
        return Err(not_found(id));
    }
    Ok(StatusCode::NO_CONTENT)
}
