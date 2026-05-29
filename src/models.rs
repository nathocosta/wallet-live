use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow; // <-- Importação obrigatória para o SQLx sem macro
use time::OffsetDateTime;

#[derive(Serialize, Clone, FromRow)] // <-- Adicionado FromRow
pub struct Asset {
    pub id: i64,
    pub name: String,
    pub unit_value: f64,
}

#[derive(FromRow)] // <-- Adicionado FromRow
pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

#[derive(Serialize, Deserialize)]
pub struct PurchaseHistory {
    #[serde(with = "time::serde::iso8601")]
    pub bought_at: OffsetDateTime,
    pub bought_for: f64,
    pub quantity_bought: f64,
    pub value_delta: f64,
}

#[derive(Serialize, FromRow)] // <-- Adicionado FromRow
pub struct OwnedAsset {
    pub id: i64,
    pub name: String,
    pub unit_value: f64,
    pub value_delta: f64,
    pub quantity_owned: f64,
    pub purchase_history: Json<Vec<PurchaseHistory>>,
}

#[derive(Serialize, FromRow)]
pub struct AssetPriceHistory {
    pub id: i64,
    pub asset_id: i64,
    pub price: f64,
    #[serde(with = "time::serde::iso8601")]
    pub timestamp: OffsetDateTime,
}