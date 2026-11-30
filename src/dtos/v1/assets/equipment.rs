use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::equipment;
use crate::utils::{validate_non_blank, validate_positive_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EquipmentResponse {
    pub id: i32,
    pub brewery_id: i32,
    pub type_id: i32,
    pub name: String,
    pub capacity_gallons: Decimal,
}

impl From<equipment::Model> for EquipmentResponse {
    fn from(m: equipment::Model) -> Self {
        Self {
            id: m.id,
            brewery_id: m.brewery_id,
            type_id: m.type_id,
            name: m.name,
            capacity_gallons: m.capacity_gallons,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct EquipmentFilterQuery {
    pub brewery_id: Option<i32>,
    pub type_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateEquipmentRequest {
    #[validate(range(min = 1, message = "brewery_id must be positive"))]
    pub brewery_id: i32,
    #[validate(range(min = 1, message = "type_id must be positive"))]
    pub type_id: i32,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "capacity_gallons must be greater than 0"
    ))]
    pub capacity_gallons: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateEquipmentRequest {
    #[validate(range(min = 1, message = "brewery_id must be positive"))]
    pub brewery_id: Option<i32>,
    #[validate(range(min = 1, message = "type_id must be positive"))]
    pub type_id: Option<i32>,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "capacity_gallons must be greater than 0"
    ))]
    pub capacity_gallons: Option<Decimal>,
}
