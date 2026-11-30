use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::bright_tank_logs;
use crate::utils::validate_carbonation_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BrightTankLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub vessel_id: i32,
    pub transfer_date: NaiveDate,
    pub carbonation_vol: Decimal,
}

impl From<bright_tank_logs::Model> for BrightTankLogResponse {
    fn from(m: bright_tank_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            vessel_id: m.vessel_id,
            transfer_date: m.transfer_date,
            carbonation_vol: m.carbonation_vol,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct BrightTankLogFilterQuery {
    pub batch_id: Option<i32>,
    pub vessel_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBrightTankLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "vessel_id must be positive"))]
    pub vessel_id: i32,
    pub transfer_date: NaiveDate,
    #[validate(custom(
        function = "validate_carbonation_decimal",
        message = "carbonation_vol must be between 0 and 9.99"
    ))]
    pub carbonation_vol: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBrightTankLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "vessel_id must be positive"))]
    pub vessel_id: Option<i32>,
    pub transfer_date: Option<NaiveDate>,
    #[validate(custom(
        function = "validate_carbonation_decimal",
        message = "carbonation_vol must be between 0 and 9.99"
    ))]
    pub carbonation_vol: Option<Decimal>,
}
