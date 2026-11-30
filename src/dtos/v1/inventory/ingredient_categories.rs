use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::ingredient_categories;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IngredientCategoryResponse {
    pub id: i32,
    pub name: String,
    pub description: String,
}

impl From<ingredient_categories::Model> for IngredientCategoryResponse {
    fn from(m: ingredient_categories::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct IngredientCategoryFilterQuery {
    pub name: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateIngredientCategoryRequest {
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
pub struct UpdateIngredientCategoryRequest {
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
