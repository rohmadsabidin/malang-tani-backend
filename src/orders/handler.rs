use super::model::{CreateOrder, ItemRow, Order, OrderItem, OrderRow, Status, UpdateStatus};
use crate::{
    error::{AppError, AppResult},
    state::AppState,
    util::{ApiJson, ApiPath, require_len, to_i32},
};
use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::collections::{BTreeMap, HashMap};

const ORDER_COLS: &str =
    "id, order_no, customer_name, customer_phone, customer_address, total, status, created_at, updated_at";

async fn load_orders(pool: &PgPool, only: Option<i64>) -> AppResult<Vec<Order>> {
    let rows: Vec<OrderRow> = sqlx::query_as(sql!(
        "SELECT {ORDER_COLS} FROM orders WHERE ($1::bigint IS NULL OR id = $1) ORDER BY id DESC"
    ))
    .bind(only)
    .fetch_all(pool)
    .await?;
    let ids: Vec<i64> = rows.iter().map(|o| o.id).collect();
    let items: Vec<ItemRow> = sqlx::query_as(
        "SELECT id, order_id, product_id, product_name, price, qty, subtotal FROM order_items \
         WHERE order_id = ANY($1) ORDER BY id",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let mut by_order: HashMap<i64, Vec<OrderItem>> = HashMap::new();
    for item in items {
        by_order.entry(item.order_id).or_default().push(item.into());
    }
    Ok(rows
        .into_iter()
        .map(|o| {
            let items = by_order.remove(&o.id).unwrap_or_default();
            Order::new(o, items)
        })
        .collect())
}

async fn load_one(pool: &PgPool, id: i64) -> AppResult<Order> {
    load_orders(pool, Some(id))
        .await?
        .pop()
        .ok_or_else(|| AppError::NotFound(format!("Pesanan #{id} tidak ditemukan.")))
}

pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<Order>>> {
    Ok(Json(load_orders(&state.pool, None).await?))
}

pub async fn get_one(State(state): State<AppState>, ApiPath(id): ApiPath<i64>) -> AppResult<Json<Order>> {
    Ok(Json(load_one(&state.pool, id).await?))
}

/// Nomor telepon: 6-20 karakter, hanya angka dan + - ( ) spasi, minimal 6 angka.
fn valid_phone(raw: &str) -> AppResult<String> {
    let phone = require_len("Nomor telepon", raw, 6, 20)?;
    let allowed = phone.chars().all(|c| c.is_ascii_digit() || " +-()".contains(c));
    if !allowed || phone.chars().filter(char::is_ascii_digit).count() < 6 {
        return Err(AppError::BadRequest(
            "Nomor telepon hanya boleh berisi angka, +, -, ( ) dan spasi.".into(),
        ));
    }
    Ok(phone)
}

pub async fn create(
    State(state): State<AppState>,
    ApiJson(dto): ApiJson<CreateOrder>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let name = require_len("Nama pemesan", &dto.customer_name, 2, 100)?;
    let phone = valid_phone(&dto.phone)?;
    let address = require_len("Alamat", &dto.address, 10, 500)?;
    if dto.items.is_empty() || dto.items.len() > 50 {
        return Err(AppError::BadRequest("Pesanan harus berisi 1-50 barang.".into()));
    }

    // Baris produk yang sama digabung supaya tiap produk dikunci dan dikurangi sekali.
    let mut wanted: BTreeMap<i32, i64> = BTreeMap::new();
    for item in &dto.items {
        let id = i32::try_from(item.product_id)
            .ok()
            .filter(|id| *id >= 1)
            .ok_or_else(|| AppError::BadRequest(format!("Produk #{} tidak valid.", item.product_id)))?;
        if !(1..=1000).contains(&item.qty) {
            return Err(AppError::BadRequest("Jumlah per barang harus 1-1000.".into()));
        }
        *wanted.entry(id).or_insert(0) += item.qty;
    }
    let ids: Vec<i32> = wanted.keys().copied().collect();

    let mut tx = state.pool.begin().await?;

    // Kunci baris produk (urut id agar tidak deadlock) sehingga dua pesanan bersamaan tak melewati stok.
    let products: Vec<(i32, String, i64, i32)> = sqlx::query_as(
        "SELECT id, name, price::bigint, stock FROM products \
         WHERE id = ANY($1) AND COALESCE(is_active, true) ORDER BY id FOR UPDATE",
    )
    .bind(&ids)
    .fetch_all(&mut *tx)
    .await?;

    let missing: Vec<String> = ids
        .iter()
        .filter(|id| !products.iter().any(|p| p.0 == **id))
        .map(|id| id.to_string())
        .collect();
    if !missing.is_empty() {
        return Err(AppError::BadRequest(format!(
            "Produk berikut tidak ditemukan: {}.",
            missing.join(", ")
        )));
    }

    let mut total: i64 = 0;
    let mut lines = Vec::with_capacity(products.len());
    for (id, pname, price, stock) in &products {
        let qty = wanted.get(id).copied().unwrap_or(0);
        if i64::from(*stock) < qty {
            return Err(AppError::BadRequest(format!(
                "Stok \"{pname}\" tidak cukup (sisa {stock})."
            )));
        }
        let subtotal = price
            .checked_mul(qty)
            .ok_or_else(|| AppError::BadRequest("Total pesanan terlalu besar.".into()))?;
        total = total
            .checked_add(subtotal)
            .ok_or_else(|| AppError::BadRequest("Total pesanan terlalu besar.".into()))?;
        lines.push((*id, pname.clone(), *price, qty, subtotal));
    }

    let (order_id, order_no): (i64, String) = sqlx::query_as(
        "INSERT INTO orders (order_no, customer_name, customer_phone, customer_address, total, status) \
         VALUES ('MT-' || to_char(timezone('Asia/Jakarta', now()), 'YYMMDD') || '-' || \
                 upper(substr(replace(gen_random_uuid()::text, '-', ''), 1, 6)), \
                 $1, $2, $3, $4, 'menunggu') RETURNING id, order_no",
    )
    .bind(name)
    .bind(phone)
    .bind(address)
    .bind(total)
    .fetch_one(&mut *tx)
    .await?;

    for (id, pname, price, qty, subtotal) in &lines {
        let qty_i32 = to_i32("Jumlah", *qty)?;
        sqlx::query(
            "INSERT INTO order_items (order_id, product_id, product_name, price, qty, subtotal) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(order_id)
        .bind(i64::from(*id))
        .bind(pname)
        .bind(price)
        .bind(qty_i32)
        .bind(subtotal)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE products SET stock = stock - $2, updated_at = timezone('utc', now()) WHERE id = $1")
            .bind(id)
            .bind(qty_i32)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    // Pesanan sudah tersimpan (commit). Bila membaca ulang gagal, tetap balas 201 agar klien tidak mengulang
    // dan membuat pesanan ganda; `order` hanya pelengkap.
    let message = format!("Pesanan {order_no} berhasil dibuat. Total: Rp{total}.");
    let order = match load_one(&state.pool, order_id).await {
        Ok(order) => serde_json::to_value(order).unwrap_or(Value::Null),
        Err(e) => {
            tracing::error!("pesanan #{order_id} tersimpan tapi gagal dibaca ulang: {e}");
            Value::Null
        }
    };
    Ok((
        StatusCode::CREATED,
        Json(json!({ "message": message, "orderId": order_id, "order": order })),
    ))
}

pub async fn update_status(
    State(state): State<AppState>,
    ApiPath(id): ApiPath<i64>,
    ApiJson(dto): ApiJson<UpdateStatus>,
) -> AppResult<Json<Order>> {
    let target = Status::from_api(&dto.status).ok_or_else(|| {
        AppError::BadRequest("Status tidak valid. Pilihan: MENUNGGU, DIPROSES, SELESAI, BATAL.".into())
    })?;

    let mut tx = state.pool.begin().await?;
    let current: Option<String> = sqlx::query_scalar("SELECT status FROM orders WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let current_raw = current.ok_or_else(|| AppError::NotFound(format!("Pesanan #{id} tidak ditemukan.")))?;
    let current = Status::from_db(&current_raw)
        .ok_or_else(|| AppError::Internal(format!("status pesanan #{id} tidak dikenal: {current_raw}")))?;

    if current != target {
        if !current.can_become(target) {
            return Err(AppError::Conflict(format!(
                "Pesanan berstatus {} tidak bisa diubah ke {}.",
                current.to_api(),
                target.to_api()
            )));
        }
        if target == Status::Batal {
            // Batal bersifat final (lihat can_become), jadi stok kembali tepat satu kali.
            // Kunci produk urut id (sama seperti saat membuat pesanan) agar dua pembatalan tidak deadlock.
            sqlx::query(
                "SELECT id FROM products WHERE id IN \
                 (SELECT product_id FROM order_items WHERE order_id = $1 AND product_id IS NOT NULL) \
                 ORDER BY id FOR UPDATE",
            )
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE products p SET stock = p.stock + s.qty, updated_at = timezone('utc', now()) \
                 FROM (SELECT product_id, SUM(qty)::int AS qty FROM order_items \
                       WHERE order_id = $1 AND product_id IS NOT NULL GROUP BY product_id) s \
                 WHERE p.id = s.product_id",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }
        sqlx::query("UPDATE orders SET status = $2, updated_at = timezone('utc', now()) WHERE id = $1")
            .bind(id)
            .bind(target.to_db())
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(load_one(&state.pool, id).await?))
}
