use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::dry_hopping_logs;
use crate::utils::validate_positive_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DryHoppingLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub lot_id: i32,
    pub amount: Decimal,
    pub addition_date: NaiveDate,
}

impl From<dry_hopping_logs::Model> for DryHoppingLogResponse {
    fn from(m: dry_hopping_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            lot_id: m.lot_id,
            amount: m.amount,
            addition_date: m.addition_date,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct DryHoppingLogFilterQuery {
    pub batch_id: Option<i32>,
    pub lot_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateDryHoppingLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "lot_id must be positive"))]
    pub lot_id: i32,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "amount must be greater than 0"
    ))]
    pub amount: Decimal,
    pub addition_date: NaiveDate,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateDryHoppingLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "lot_id must be positive"))]
    pub lot_id: Option<i32>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "amount must be greater than 0"
    ))]
    pub amount: Option<Decimal>,
    pub addition_date: Option<NaiveDate>,
}
