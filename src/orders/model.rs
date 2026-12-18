use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Status di API (huruf besar, dibaca FE/CMS) vs di database Neon (huruf kecil, `dibatalkan`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Menunggu,
    Diproses,
    Selesai,
    Batal,
}

impl Status {
    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "menunggu" => Some(Self::Menunggu),
            "diproses" => Some(Self::Diproses),
            "selesai" => Some(Self::Selesai),
            "dibatalkan" => Some(Self::Batal),
            _ => None,
        }
    }

    pub fn from_api(s: &str) -> Option<Self> {
        match s {
            "MENUNGGU" => Some(Self::Menunggu),
            "DIPROSES" => Some(Self::Diproses),
            "SELESAI" => Some(Self::Selesai),
            "BATAL" => Some(Self::Batal),
            _ => None,
        }
    }

    pub fn to_db(self) -> &'static str {
        match self {
            Self::Menunggu => "menunggu",
            Self::Diproses => "diproses",
            Self::Selesai => "selesai",
            Self::Batal => "dibatalkan",
        }
    }

    pub fn to_api(self) -> &'static str {
        match self {
            Self::Menunggu => "MENUNGGU",
            Self::Diproses => "DIPROSES",
            Self::Selesai => "SELESAI",
            Self::Batal => "BATAL",
        }
    }

    /// Menunggu -> Diproses -> Selesai (boleh langsung Selesai); Batal dari Menunggu/Diproses.
    /// Selesai dan Batal final, sehingga stok hanya bisa dikembalikan satu kali.
    pub fn can_become(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Menunggu, Self::Diproses | Self::Selesai | Self::Batal)
                | (Self::Diproses, Self::Selesai | Self::Batal)
        )
    }
}

#[derive(FromRow)]
pub struct OrderRow {
    pub id: i64,
    pub order_no: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_address: String,
    pub total: i64,
    pub status: String,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

#[derive(FromRow)]
pub struct ItemRow {
    pub id: i64,
    pub order_id: i64,
    pub product_id: Option<i64>,
    pub product_name: String,
    pub price: i64,
    pub qty: i32,
    pub subtotal: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
    pub id: i64,
    pub product_id: Option<i64>,
    pub product_name: String,
    pub qty: i32,
    pub price: i64,
    pub subtotal: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub id: i64,
    pub order_no: String,
    pub customer_name: String,
    pub phone: String,
    pub address: String,
    pub total: i64,
    pub status: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub items: Vec<OrderItem>,
}

impl Order {
    pub fn new(r: OrderRow, items: Vec<OrderItem>) -> Self {
        let status = Status::from_db(&r.status).map_or_else(|| r.status.to_uppercase(), |s| s.to_api().to_string());
        Self {
            id: r.id,
            order_no: r.order_no,
            customer_name: r.customer_name,
            phone: r.customer_phone,
            address: r.customer_address,
            total: r.total,
            status,
            created_at: r.created_at.map(|t| t.and_utc()),
            updated_at: r.updated_at.map(|t| t.and_utc()),
            items,
        }
    }
}

impl From<ItemRow> for OrderItem {
    fn from(i: ItemRow) -> Self {
        Self {
            id: i.id,
            product_id: i.product_id,
            product_name: i.product_name,
            qty: i.qty,
            price: i.price,
            subtotal: i.subtotal,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrder {
    pub customer_name: String,
    pub phone: String,
    pub address: String,
    pub items: Vec<CreateOrderItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateOrderItem {
    pub product_id: i64,
    pub qty: i64,
}

#[derive(Deserialize)]
pub struct UpdateStatus {
    pub status: String,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn status_bolak_balik_db_dan_api() {
        for s in [Status::Menunggu, Status::Diproses, Status::Selesai, Status::Batal] {
            assert_eq!(Status::from_db(s.to_db()), Some(s));
            assert_eq!(Status::from_api(s.to_api()), Some(s));
        }
        assert_eq!(Status::from_db("dibatalkan"), Some(Status::Batal));
        assert_eq!(Status::from_api("BATAL"), Some(Status::Batal));
        assert_eq!(Status::from_api("batal"), None);
    }

    #[test]
    fn aturan_perpindahan_status() {
        use Status::*;
        assert!(Menunggu.can_become(Diproses) && Diproses.can_become(Selesai));
        assert!(Menunggu.can_become(Batal) && Diproses.can_become(Batal));
        assert!(!Selesai.can_become(Batal), "selesai tidak boleh dibatalkan");
        assert!(
            !Batal.can_become(Menunggu) && !Batal.can_become(Batal),
            "batal final, stok tak kembali dua kali"
        );
        assert!(!Diproses.can_become(Menunggu));
    }
}
