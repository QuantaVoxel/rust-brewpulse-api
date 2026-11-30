use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::equipment_types;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EquipmentTypeResponse {
    pub id: i32,
    pub name: String,
    pub description: String,
}

impl From<equipment_types::Model> for EquipmentTypeResponse {
    fn from(m: equipment_types::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateEquipmentTypeRequest {
    #[validate(
        length(min = 1, max = 50, message = "name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateEquipmentTypeRequest {
    #[validate(
        length(min = 1, max = 50, message = "name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: Option<String>,
}
