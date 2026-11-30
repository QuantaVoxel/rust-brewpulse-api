use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::inventory_lots;
use crate::utils::{validate_non_blank, validate_positive_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct InventoryLotResponse {
    pub id: i32,
    pub ingredient_id: i32,
    pub supplier_id: i32,
    pub lot_number: String,
    pub quantity_received: Decimal,
    pub received_date: NaiveDate,
    pub expiration_date: NaiveDate,
}

impl From<inventory_lots::Model> for InventoryLotResponse {
    fn from(m: inventory_lots::Model) -> Self {
        Self {
            id: m.id,
            ingredient_id: m.ingredient_id,
            supplier_id: m.supplier_id,
            lot_number: m.lot_number,
            quantity_received: m.quantity_received,
            received_date: m.received_date,
            expiration_date: m.expiration_date,
        }
    }
}

#[derive(Debug, Default, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct InventoryLotFilterQuery {
    pub ingredient_id: Option<i32>,
    pub supplier_id: Option<i32>,
    pub expiring_before: Option<NaiveDate>,
    pub fifo: Option<bool>,
}

#[derive(Debug, Default, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct ExpiringLotQuery {
    pub before: Option<NaiveDate>,
    pub ingredient_id: Option<i32>,
    pub supplier_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateInventoryLotRequest {
    #[validate(range(min = 1, message = "ingredient_id must be positive"))]
    pub ingredient_id: i32,
    #[validate(range(min = 1, message = "supplier_id must be positive"))]
    pub supplier_id: i32,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "lot_number must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "lot_number cannot be blank")
    )]
    pub lot_number: String,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "quantity_received must be greater than 0"
    ))]
    pub quantity_received: Decimal,
    pub received_date: NaiveDate,
    pub expiration_date: NaiveDate,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateInventoryLotRequest {
    #[validate(range(min = 1, message = "ingredient_id must be positive"))]
    pub ingredient_id: Option<i32>,
    #[validate(range(min = 1, message = "supplier_id must be positive"))]
    pub supplier_id: Option<i32>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "lot_number must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "lot_number cannot be blank")
    )]
    pub lot_number: Option<String>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "quantity_received must be greater than 0"
    ))]
    pub quantity_received: Option<Decimal>,
    pub received_date: Option<NaiveDate>,
    pub expiration_date: Option<NaiveDate>,
}
