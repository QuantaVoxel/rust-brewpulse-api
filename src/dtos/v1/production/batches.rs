use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::batches;
use crate::utils::validate_positive_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchResponse {
    pub id: i32,
    pub recipe_id: i32,
    pub yeast_generation_id: i32,
    pub brew_date: NaiveDate,
    pub volume_gallons: Decimal,
}

impl From<batches::Model> for BatchResponse {
    fn from(m: batches::Model) -> Self {
        Self {
            id: m.id,
            recipe_id: m.recipe_id,
            yeast_generation_id: m.yeast_generation_id,
            brew_date: m.brew_date,
            volume_gallons: m.volume_gallons,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct BatchFilterQuery {
    pub recipe_id: Option<i32>,
    pub yeast_generation_id: Option<i32>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBatchRequest {
    #[validate(range(min = 1, message = "recipe_id must be positive"))]
    pub recipe_id: i32,
    #[validate(range(min = 1, message = "yeast_generation_id must be positive"))]
    pub yeast_generation_id: i32,
    pub brew_date: NaiveDate,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_gallons must be greater than 0"
    ))]
    pub volume_gallons: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBatchRequest {
    #[validate(range(min = 1, message = "recipe_id must be positive"))]
    pub recipe_id: Option<i32>,
    #[validate(range(min = 1, message = "yeast_generation_id must be positive"))]
    pub yeast_generation_id: Option<i32>,
    pub brew_date: Option<NaiveDate>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_gallons must be greater than 0"
    ))]
    pub volume_gallons: Option<Decimal>,
}
