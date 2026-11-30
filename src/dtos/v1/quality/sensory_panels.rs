use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::sensory_panels;
use crate::utils::validate_sensory_rating_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SensoryPanelResponse {
    pub id: i32,
    pub batch_id: i32,
    pub panel_date: NaiveDate,
    pub overall_rating: Decimal,
}

impl From<sensory_panels::Model> for SensoryPanelResponse {
    fn from(m: sensory_panels::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            panel_date: m.panel_date,
            overall_rating: m.overall_rating,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct SensoryPanelFilterQuery {
    pub batch_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSensoryPanelRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    pub panel_date: NaiveDate,
    #[validate(custom(
        function = "validate_sensory_rating_decimal",
        message = "overall_rating must be between 0 and 99.9"
    ))]
    pub overall_rating: Option<Decimal>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSensoryPanelRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    pub panel_date: Option<NaiveDate>,
    #[validate(custom(
        function = "validate_sensory_rating_decimal",
        message = "overall_rating must be between 0 and 99.9"
    ))]
    pub overall_rating: Option<Decimal>,
}
