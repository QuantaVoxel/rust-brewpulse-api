use chrono::NaiveDate;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::packaging_runs;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackagingRunResponse {
    pub id: i32,
    pub batch_id: i32,
    pub packaging_type_id: i32,
    pub run_date: NaiveDate,
    pub quantity_packaged: i32,
}

impl From<packaging_runs::Model> for PackagingRunResponse {
    fn from(m: packaging_runs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            packaging_type_id: m.packaging_type_id,
            run_date: m.run_date,
            quantity_packaged: m.quantity_packaged,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct PackagingRunFilterQuery {
    pub batch_id: Option<i32>,
    pub packaging_type_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePackagingRunRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "packaging_type_id must be positive"))]
    pub packaging_type_id: i32,
    pub run_date: NaiveDate,
    #[validate(range(min = 1, message = "quantity_packaged must be greater than 0"))]
    pub quantity_packaged: i32,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "warehouse_location must be between 1 and 100 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "warehouse_location cannot be blank"
        )
    )]
    pub warehouse_location: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdatePackagingRunRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "packaging_type_id must be positive"))]
    pub packaging_type_id: Option<i32>,
    pub run_date: Option<NaiveDate>,
    #[validate(range(min = 1, message = "quantity_packaged must be greater than 0"))]
    pub quantity_packaged: Option<i32>,
}
