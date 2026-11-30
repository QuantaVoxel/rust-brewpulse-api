use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::sales_orders;
use crate::utils::validate_non_negative_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SalesOrderResponse {
    pub id: i32,
    pub customer_id: i32,
    pub order_date: NaiveDate,
    pub total_amount: Decimal,
}

impl From<sales_orders::Model> for SalesOrderResponse {
    fn from(m: sales_orders::Model) -> Self {
        Self {
            id: m.id,
            customer_id: m.customer_id,
            order_date: m.order_date,
            total_amount: m.total_amount,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct SalesOrderFilterQuery {
    pub customer_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, ToSchema)]
pub struct CreateSalesOrderItemInput {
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
pub struct CreateSalesOrderRequest {
    #[validate(range(min = 1, message = "customer_id must be positive"))]
    pub customer_id: i32,
    pub order_date: NaiveDate,
    #[serde(default)]
    #[validate(nested)]
    pub items: Vec<CreateSalesOrderItemInput>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSalesOrderRequest {
    #[validate(range(min = 1, message = "customer_id must be positive"))]
    pub customer_id: Option<i32>,
    pub order_date: Option<NaiveDate>,
    #[validate(custom(
        function = "validate_non_negative_decimal",
        message = "total_amount must be greater than or equal to 0"
    ))]
    pub total_amount: Option<Decimal>,
}
