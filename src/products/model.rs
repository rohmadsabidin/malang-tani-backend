use crate::categories::model::Category;
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub const DEFAULT_EMOJI: &str = "🌾";

/// Baris hasil JOIN products + categories (skema Neon, snake_case).
#[derive(FromRow)]
pub struct ProductRow {
    pub id: i32,
    pub category_id: Option<i32>,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: i64,
    pub stock: i32,
    pub emoji: Option<String>,
    pub image_url: Option<String>,
    pub is_featured: Option<bool>,
    pub is_active: Option<bool>,
    pub cocok_untuk: Option<String>,
    pub dosis_cara_pakai: Option<String>,
    pub kandungan: Option<String>,
    pub no_pendaftaran: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
    pub category_name: Option<String>,
    pub category_slug: Option<String>,
    pub category_description: Option<String>,
}

/// JSON camelCase yang dibaca FE dan CMS.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: i32,
    pub name: String,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub price: i64,
    pub stock: i32,
    pub emoji: String,
    pub category_id: Option<i32>,
    pub category: Option<Category>,
    pub image_url: Option<String>,
    pub is_featured: bool,
    pub is_active: bool,
    pub cocok_untuk: Option<String>,
    pub dosis_cara_pakai: Option<String>,
    pub kandungan: Option<String>,
    pub no_pendaftaran: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<ProductRow> for Product {
    fn from(r: ProductRow) -> Self {
        let category = match (r.category_id, r.category_name, r.category_slug) {
            (Some(id), Some(name), Some(slug)) => Some(Category {
                id,
                name,
                slug,
                description: r.category_description,
            }),
            _ => None,
        };
        Self {
            id: r.id,
            name: r.name,
            slug: r.slug,
            description: r.description,
            price: r.price,
            stock: r.stock,
            emoji: r
                .emoji
                .filter(|e| !e.is_empty())
                .unwrap_or_else(|| DEFAULT_EMOJI.into()),
            category_id: r.category_id,
            category,
            image_url: r.image_url,
            is_featured: r.is_featured.unwrap_or(false),
            is_active: r.is_active.unwrap_or(true),
            cocok_untuk: r.cocok_untuk,
            dosis_cara_pakai: r.dosis_cara_pakai,
            kandungan: r.kandungan,
            no_pendaftaran: r.no_pendaftaran,
            created_at: r.created_at.map(|t| t.and_utc()),
            updated_at: r.updated_at.map(|t| t.and_utc()),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProduct {
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub price: i64,
    pub stock: i64,
    pub emoji: Option<String>,
    pub category_id: i32,
    pub image_url: Option<String>,
    pub is_featured: Option<bool>,
    pub is_active: Option<bool>,
    pub cocok_untuk: Option<String>,
    pub dosis_cara_pakai: Option<String>,
    pub kandungan: Option<String>,
    pub no_pendaftaran: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProduct {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub price: Option<i64>,
    pub stock: Option<i64>,
    pub emoji: Option<String>,
    pub category_id: Option<i32>,
    pub image_url: Option<String>,
    pub is_featured: Option<bool>,
    pub is_active: Option<bool>,
    pub cocok_untuk: Option<String>,
    pub dosis_cara_pakai: Option<String>,
    pub kandungan: Option<String>,
    pub no_pendaftaran: Option<String>,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub search: Option<String>,
    pub category: Option<String>,
}
