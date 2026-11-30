use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::recipe_ingredients;
use crate::utils::validate_positive_decimal;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecipeIngredientResponse {
    pub id: i32,
    pub recipe_id: i32,
    pub ingredient_id: i32,
    pub amount: Decimal,
    pub addition_time_minutes: i32,
}

impl From<recipe_ingredients::Model> for RecipeIngredientResponse {
    fn from(m: recipe_ingredients::Model) -> Self {
        Self {
            id: m.id,
            recipe_id: m.recipe_id,
            ingredient_id: m.ingredient_id,
            amount: m.amount,
            addition_time_minutes: m.addition_time_minutes,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct RecipeIngredientFilterQuery {
    pub recipe_id: Option<i32>,
    pub ingredient_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateRecipeIngredientRequest {
    #[validate(range(min = 1, message = "recipe_id must be positive"))]
    pub recipe_id: i32,
    #[validate(range(min = 1, message = "ingredient_id must be positive"))]
    pub ingredient_id: i32,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "amount must be greater than 0"
    ))]
    pub amount: Decimal,
    #[validate(range(
        min = 0,
        message = "addition_time_minutes must be greater than or equal to 0"
    ))]
    pub addition_time_minutes: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateRecipeIngredientRequest {
    #[validate(range(min = 1, message = "recipe_id must be positive"))]
    pub recipe_id: Option<i32>,
    #[validate(range(min = 1, message = "ingredient_id must be positive"))]
    pub ingredient_id: Option<i32>,
    #[validate(custom(
        function = "validate_positive_decimal",
        message = "amount must be greater than 0"
    ))]
    pub amount: Option<Decimal>,
    #[validate(range(
        min = 0,
        message = "addition_time_minutes must be greater than or equal to 0"
    ))]
    pub addition_time_minutes: Option<i32>,
}
