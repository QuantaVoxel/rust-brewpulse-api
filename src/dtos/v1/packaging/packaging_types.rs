use rust_decimal::Decimal;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::packaging_types;
use crate::utils::{validate_non_blank, validate_positive_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackagingTypeResponse {
    pub id: i32,
    pub name: String,
    pub volume_ounces: Decimal,
}

impl From<packaging_types::Model> for PackagingTypeResponse {
    fn from(m: packaging_types::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            volume_ounces: m.volume_ounces,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePackagingTypeRequest {
    #[validate(
        length(min = 1, max = 50, message = "name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_ounces must be greater than 0"
    ))]
    pub volume_ounces: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdatePackagingTypeRequest {
    #[validate(
        length(min = 1, max = 50, message = "name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "volume_ounces must be greater than 0"
    ))]
    pub volume_ounces: Option<Decimal>,
}
