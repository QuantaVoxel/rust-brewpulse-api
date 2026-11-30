use rust_decimal::Decimal;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::quality_parameters;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QualityParameterResponse {
    pub id: i32,
    pub name: String,
    pub min_acceptable: Decimal,
    pub max_acceptable: Decimal,
}

impl From<quality_parameters::Model> for QualityParameterResponse {
    fn from(m: quality_parameters::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            min_acceptable: m.min_acceptable,
            max_acceptable: m.max_acceptable,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateQualityParameterRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    pub min_acceptable: Decimal,
    pub max_acceptable: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateQualityParameterRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    pub min_acceptable: Option<Decimal>,
    pub max_acceptable: Option<Decimal>,
}
