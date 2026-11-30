use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::ingredients;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IngredientResponse {
    pub id: i32,
    pub category_id: i32,
    pub name: String,
    pub unit_of_measure: String,
}

impl From<ingredients::Model> for IngredientResponse {
    fn from(m: ingredients::Model) -> Self {
        Self {
            id: m.id,
            category_id: m.category_id,
            name: m.name,
            unit_of_measure: m.unit_of_measure,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct IngredientFilterQuery {
    pub category_id: Option<i32>,
    pub unit_of_measure: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateIngredientRequest {
    #[validate(range(min = 1, message = "category_id must be positive"))]
    pub category_id: i32,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(
            min = 1,
            max = 20,
            message = "unit_of_measure must be between 1 and 20 characters"
        ),
        custom(function = "validate_non_blank", message = "unit_of_measure cannot be blank")
    )]
    pub unit_of_measure: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateIngredientRequest {
    #[validate(range(min = 1, message = "category_id must be positive"))]
    pub category_id: Option<i32>,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 20,
            message = "unit_of_measure must be between 1 and 20 characters"
        ),
        custom(function = "validate_non_blank", message = "unit_of_measure cannot be blank")
    )]
    pub unit_of_measure: Option<String>,
}
