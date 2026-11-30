use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::sales_order_items;
use crate::utils::validate_non_negative_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SalesOrderItemResponse {
    pub id: i32,
    pub order_id: i32,
    pub packaged_inventory_id: i32,
    pub quantity_ordered: i32,
    pub unit_price: Decimal,
}

impl From<sales_order_items::Model> for SalesOrderItemResponse {
    fn from(m: sales_order_items::Model) -> Self {
        Self {
            id: m.id,
            order_id: m.order_id,
            packaged_inventory_id: m.packaged_inventory_id,
            quantity_ordered: m.quantity_ordered,
            unit_price: m.unit_price,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct SalesOrderItemFilterQuery {
    pub order_id: Option<i32>,
    pub packaged_inventory_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSalesOrderItemRequest {
    #[validate(range(min = 1, message = "order_id must be positive"))]
    pub order_id: i32,
    #[validate(range(min = 1, message = "packaged_inventory_id must be positive"))]
    pub packaged_inventory_id: i32,
    #[validate(range(min = 1, message = "quantity_ordered must be greater than 0"))]
    pub quantity_ordered: i32,
    #[validate(custom(
        function = "validate_non_negative_decimal",
        message = "unit_price must be greater than or equal to 0"
    ))]
    pub unit_price: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSalesOrderItemRequest {
    #[validate(range(min = 1, message = "order_id must be positive"))]
    pub order_id: Option<i32>,
    #[validate(range(min = 1, message = "packaged_inventory_id must be positive"))]
    pub packaged_inventory_id: Option<i32>,
    #[validate(range(min = 1, message = "quantity_ordered must be greater than 0"))]
    pub quantity_ordered: Option<i32>,
    #[validate(custom(
        function = "validate_non_negative_decimal",
        message = "unit_price must be greater than or equal to 0"
    ))]
    pub unit_price: Option<Decimal>,
}
