use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::fermentation_logs;
use crate::utils::{validate_gravity_decimal, validate_ph_decimal, validate_temperature_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FermentationLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub vessel_id: i32,
    pub log_date: NaiveDateTime,
    pub temperature: Decimal,
    pub gravity: Decimal,
    pub ph: Decimal,
}

impl From<fermentation_logs::Model> for FermentationLogResponse {
    fn from(m: fermentation_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            vessel_id: m.vessel_id,
            log_date: m.log_date,
            temperature: m.temperature,
            gravity: m.gravity,
            ph: m.ph,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct FermentationLogFilterQuery {
    pub batch_id: Option<i32>,
    pub vessel_id: Option<i32>,
    pub start_date: Option<NaiveDateTime>,
    pub end_date: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
pub struct CreateFermentationLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "vessel_id must be positive"))]
    pub vessel_id: i32,
    pub log_date: NaiveDateTime,
    #[validate(custom(
        function = "validate_temperature_decimal",
        message = "temperature must be between -999.99 and 999.99"
    ))]
    pub temperature: Decimal,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "gravity must be greater than 0 and less than 10"
    ))]
    pub gravity: Decimal,
    #[validate(custom(
        function = "validate_ph_decimal",
        message = "ph must be between 0 and 9.99"
    ))]
    pub ph: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct BulkCreateFermentationLogsRequest {
    #[validate(
        length(
            min = 1,
            max = 500,
            message = "logs must contain between 1 and 500 entries"
        ),
        nested
    )]
    pub logs: Vec<CreateFermentationLogRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BulkCreateFermentationLogsResponse {
    pub inserted: usize,
    pub logs: Vec<FermentationLogResponse>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateFermentationLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "vessel_id must be positive"))]
    pub vessel_id: Option<i32>,
    pub log_date: Option<NaiveDateTime>,
    #[validate(custom(
        function = "validate_temperature_decimal",
        message = "temperature must be between -999.99 and 999.99"
    ))]
    pub temperature: Option<Decimal>,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "gravity must be greater than 0 and less than 10"
    ))]
    pub gravity: Option<Decimal>,
    #[validate(custom(
        function = "validate_ph_decimal",
        message = "ph must be between 0 and 9.99"
    ))]
    pub ph: Option<Decimal>,
}
