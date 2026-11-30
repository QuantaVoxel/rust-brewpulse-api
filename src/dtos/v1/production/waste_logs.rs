use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::waste_logs;
use crate::utils::{validate_non_blank, validate_positive_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct WasteLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub employee_id: i32,
    pub waste_date: NaiveDate,
    pub volume_lost_gallons: Decimal,
    pub reason: String,
}

impl From<waste_logs::Model> for WasteLogResponse {
    fn from(m: waste_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            employee_id: m.employee_id,
            waste_date: m.waste_date,
            volume_lost_gallons: m.volume_lost_gallons,
            reason: m.reason,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct WasteLogFilterQuery {
    pub batch_id: Option<i32>,
    pub employee_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateWasteLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: i32,
    pub waste_date: NaiveDate,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_lost_gallons must be greater than 0"
    ))]
    pub volume_lost_gallons: Decimal,
    #[validate(
        length(min = 1, message = "reason cannot be empty"),
        custom(function = "validate_non_blank", message = "reason cannot be blank")
    )]
    pub reason: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateWasteLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
    pub waste_date: Option<NaiveDate>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_lost_gallons must be greater than 0"
    ))]
    pub volume_lost_gallons: Option<Decimal>,
    #[validate(
        length(min = 1, message = "reason cannot be empty"),
        custom(function = "validate_non_blank", message = "reason cannot be blank")
    )]
    pub reason: Option<String>,
}
