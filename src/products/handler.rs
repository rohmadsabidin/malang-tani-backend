use super::model::{CreateProduct, DEFAULT_EMOJI, ListQuery, Product, ProductRow, UpdateProduct};
use crate::{
    auth::middleware::MaybeAdmin,
    error::{AppError, AppResult},
    state::AppState,
    util::{ApiJson, ApiPath, ApiQuery, non_negative, opt_len, require_len, slugify, to_i32},
};
use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

const SELECT: &str = "SELECT p.id, p.category_id, p.name, p.slug, p.description, p.price::bigint AS price, \
    p.stock, p.emoji, p.image_url, p.is_featured, p.is_active, p.cocok_untuk, p.dosis_cara_pakai, \
    p.kandungan, p.no_pendaftaran, p.created_at, p.updated_at, \
    c.name AS category_name, c.slug AS category_slug, c.description AS category_description \
    FROM products p LEFT JOIN categories c ON c.id = p.category_id";

const MAX_PRICE: i64 = 1_000_000_000_000;
const MAX_STOCK: i64 = 100_000_000;
const MAX_TEXT: usize = 2000;
const MAX_FILTER: usize = 100;

fn valid_image_url(url: Option<String>) -> AppResult<Option<String>> {
    let url = opt_len("Alamat foto", url, 500)?;
    match url.as_deref() {
        None => Ok(None),
        // Kosong disimpan sebagai NULL, bukan '' (agar FE tidak merender <img src="">).
        Some("") => Ok(None),
        Some(u) if u.starts_with("https://") || u.starts_with("http://") => Ok(url),
        Some(_) => Err(AppError::BadRequest(
            "Alamat foto harus diawali http:// atau https://.".into(),
        )),
    }
}

fn validate_money_stock(price: Option<i64>, stock: Option<i64>) -> AppResult<()> {
    if let Some(p) = price {
        non_negative("Harga", p)?;
        if p > MAX_PRICE {
            return Err(AppError::BadRequest("Harga terlalu besar.".into()));
        }
    }
    if let Some(s) = stock {
        non_negative("Stok", s)?;
        if s > MAX_STOCK {
            return Err(AppError::BadRequest("Stok terlalu besar.".into()));
        }
    }
    Ok(())
}

fn valid_slug(raw: &str) -> AppResult<String> {
    let slug = slugify(raw);
    if slug.is_empty() || slug.len() > 200 {
        return Err(AppError::BadRequest(
            "Slug tidak valid (1-200 karakter a-z, 0-9, '-').".into(),
        ));
    }
    Ok(slug)
}

async fn ensure_category(pool: &PgPool, id: i32) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM categories WHERE id = $1)")
        .bind(id)
        .fetch_one(pool)
        .await?;
    if ok {
        Ok(())
    } else {
        Err(AppError::NotFound(format!("Kategori #{id} tidak ditemukan.")))
    }
}

async fn fetch_by_id(pool: &PgPool, id: i32, include_inactive: bool) -> AppResult<Product> {
    let row: Option<ProductRow> =
        sqlx::query_as(sql!("{SELECT} WHERE p.id = $1 AND ($2 OR COALESCE(p.is_active, true))"))
            .bind(id)
            .bind(include_inactive)
            .fetch_optional(pool)
            .await?;
    row.map(Product::from)
        .ok_or_else(|| AppError::NotFound(format!("Produk #{id} tidak ditemukan.")))
}

pub async fn list(
    State(state): State<AppState>,
    MaybeAdmin(is_admin): MaybeAdmin,
    ApiQuery(q): ApiQuery<ListQuery>,
) -> AppResult<Json<Vec<Product>>> {
    let search = q.search.filter(|s| !s.trim().is_empty());
    if search.as_ref().is_some_and(|s| s.chars().count() > MAX_FILTER) {
        return Err(AppError::BadRequest(format!(
            "Kata pencarian maksimal {MAX_FILTER} karakter."
        )));
    }
    let category = q.category.filter(|s| !s.trim().is_empty());
    if category.as_ref().is_some_and(|s| s.chars().count() > MAX_FILTER) {
        return Err(AppError::BadRequest(format!(
            "Kategori maksimal {MAX_FILTER} karakter."
        )));
    }
    let rows: Vec<ProductRow> = sqlx::query_as(sql!(
        "{SELECT} WHERE ($1::text IS NULL OR strpos(lower(p.name), lower($1)) > 0) \
         AND ($2::text IS NULL OR c.slug = $2) AND ($3 OR COALESCE(p.is_active, true)) ORDER BY p.id"
    ))
    .bind(search)
    .bind(category)
    .bind(is_admin)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows.into_iter().map(Product::from).collect()))
}

pub async fn get_one(
    State(state): State<AppState>,
    MaybeAdmin(is_admin): MaybeAdmin,
    ApiPath(id): ApiPath<i32>,
) -> AppResult<Json<Product>> {
    Ok(Json(fetch_by_id(&state.pool, id, is_admin).await?))
}

pub async fn get_by_slug(
    State(state): State<AppState>,
    MaybeAdmin(is_admin): MaybeAdmin,
    ApiPath(slug): ApiPath<String>,
) -> AppResult<Json<Product>> {
    let row: Option<ProductRow> = sqlx::query_as(sql!(
        "{SELECT} WHERE p.slug = $1 AND ($2 OR COALESCE(p.is_active, true))"
    ))
    .bind(&slug)
    .bind(is_admin)
    .fetch_optional(&state.pool)
    .await?;
    row.map(|r| Json(Product::from(r)))
        .ok_or_else(|| AppError::NotFound(format!("Produk \"{slug}\" tidak ditemukan.")))
}

pub async fn create(
    State(state): State<AppState>,
    ApiJson(dto): ApiJson<CreateProduct>,
) -> AppResult<(StatusCode, Json<Product>)> {
    let name = require_len("Nama produk", &dto.name, 1, 150)?;
    validate_money_stock(Some(dto.price), Some(dto.stock))?;
    let slug = valid_slug(dto.slug.as_deref().unwrap_or(&name))?;
    let stock = to_i32("Stok", dto.stock)?;
    let image_url = valid_image_url(dto.image_url)?;
    let description = opt_len("Deskripsi", dto.description, MAX_TEXT)?;
    let cocok_untuk = opt_len("Cocok untuk", dto.cocok_untuk, MAX_TEXT)?;
    let dosis_cara_pakai = opt_len("Dosis dan cara pakai", dto.dosis_cara_pakai, MAX_TEXT)?;
    let kandungan = opt_len("Kandungan", dto.kandungan, MAX_TEXT)?;
    let no_pendaftaran = opt_len("Nomor pendaftaran", dto.no_pendaftaran, MAX_TEXT)?;
    let emoji = opt_len("Emoji", dto.emoji, 8)?
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| DEFAULT_EMOJI.into());
    ensure_category(&state.pool, dto.category_id).await?;

    let id: i32 = sqlx::query_scalar(
        "INSERT INTO products (name, slug, description, price, stock, emoji, category_id, image_url, \
         is_featured, is_active, cocok_untuk, dosis_cara_pakai, kandungan, no_pendaftaran) \
         VALUES ($1, $2, $3, $4::bigint, $5, $6, $7, $8, COALESCE($9, false), COALESCE($10, true), $11, $12, $13, $14) \
         RETURNING id",
    )
    .bind(name)
    .bind(slug)
    .bind(description)
    .bind(dto.price)
    .bind(stock)
    .bind(emoji)
    .bind(dto.category_id)
    .bind(image_url)
    .bind(dto.is_featured)
    .bind(dto.is_active)
    .bind(cocok_untuk)
    .bind(dosis_cara_pakai)
    .bind(kandungan)
    .bind(no_pendaftaran)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(fetch_by_id(&state.pool, id, true).await?)))
}

/// PUT dan PATCH sama-sama parsial: hanya isian yang dikirim yang berubah.
pub async fn update(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i32>,
    ApiJson(dto): ApiJson<UpdateProduct>,
) -> AppResult<Json<Product>> {
    let name = dto.name.map(|n| require_len("Nama produk", &n, 1, 150)).transpose()?;
    validate_money_stock(dto.price, dto.stock)?;
    let slug = dto.slug.as_deref().map(valid_slug).transpose()?;
    let stock = dto.stock.map(|s| to_i32("Stok", s)).transpose()?;
    let image_url = valid_image_url(dto.image_url)?;
    let description = opt_len("Deskripsi", dto.description, MAX_TEXT)?;
    let cocok_untuk = opt_len("Cocok untuk", dto.cocok_untuk, MAX_TEXT)?;
    let dosis_cara_pakai = opt_len("Dosis dan cara pakai", dto.dosis_cara_pakai, MAX_TEXT)?;
    let kandungan = opt_len("Kandungan", dto.kandungan, MAX_TEXT)?;
    let no_pendaftaran = opt_len("Nomor pendaftaran", dto.no_pendaftaran, MAX_TEXT)?;
    let emoji = opt_len("Emoji", dto.emoji, 8)?.filter(|e| !e.is_empty());
    if let Some(cid) = dto.category_id {
        ensure_category(&state.pool, cid).await?;
    }

    let res = sqlx::query(
        "UPDATE products SET name = COALESCE($2, name), slug = COALESCE($3, slug), \
         description = COALESCE($4, description), price = COALESCE($5::bigint, price), \
         stock = COALESCE($6, stock), emoji = COALESCE($7, emoji), category_id = COALESCE($8, category_id), \
         image_url = COALESCE($9, image_url), is_featured = COALESCE($10, is_featured), \
         is_active = COALESCE($11, is_active), cocok_untuk = COALESCE($12, cocok_untuk), \
         dosis_cara_pakai = COALESCE($13, dosis_cara_pakai), kandungan = COALESCE($14, kandungan), \
         no_pendaftaran = COALESCE($15, no_pendaftaran), updated_at = timezone('utc', now()) \
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(slug)
    .bind(description)
    .bind(dto.price)
    .bind(stock)
    .bind(emoji)
    .bind(dto.category_id)
    .bind(image_url)
    .bind(dto.is_featured)
    .bind(dto.is_active)
    .bind(cocok_untuk)
    .bind(dosis_cara_pakai)
    .bind(kandungan)
    .bind(no_pendaftaran)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Produk #{id} tidak ditemukan.")));
    }
    Ok(Json(fetch_by_id(&state.pool, id, true).await?))
}

pub async fn remove(State(state): State<AppState>, ApiPath(id): ApiPath<i32>) -> AppResult<StatusCode> {
    let res = sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Produk #{id} tidak ditemukan.")));
    }
    Ok(StatusCode::NO_CONTENT)
}
