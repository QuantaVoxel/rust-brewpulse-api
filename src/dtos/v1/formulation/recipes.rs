use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::recipes;
use crate::utils::{validate_gravity_decimal, validate_non_blank, validate_percentage_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecipeResponse {
    pub id: i32,
    pub style_id: i32,
    pub name: String,
    pub target_og: Decimal,
    pub target_fg: Decimal,
    pub target_abv: Decimal,
    pub target_ibu: i32,
}

impl From<recipes::Model> for RecipeResponse {
    fn from(m: recipes::Model) -> Self {
        Self {
            id: m.id,
            style_id: m.style_id,
            name: m.name,
            target_og: m.target_og,
            target_fg: m.target_fg,
            target_abv: m.target_abv,
            target_ibu: m.target_ibu,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct RecipeFilterQuery {
    pub style_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateRecipeRequest {
    #[validate(range(min = 1, message = "style_id must be positive"))]
    pub style_id: i32,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "target_og must be greater than 0 and less than 10"
    ))]
    pub target_og: Decimal,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "target_fg must be greater than 0 and less than 10"
    ))]
    pub target_fg: Decimal,
    #[validate(custom(
        function = "validate_percentage_decimal",
        message = "target_abv must be between 0 and 99.99"
    ))]
    pub target_abv: Decimal,
    #[validate(range(min = 0, message = "target_ibu must be greater than or equal to 0"))]
    pub target_ibu: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateRecipeRequest {
    #[validate(range(min = 1, message = "style_id must be positive"))]
    pub style_id: Option<i32>,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "target_og must be greater than 0 and less than 10"
    ))]
    pub target_og: Option<Decimal>,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "target_fg must be greater than 0 and less than 10"
    ))]
    pub target_fg: Option<Decimal>,
    #[validate(custom(
        function = "validate_percentage_decimal",
        message = "target_abv must be between 0 and 99.99"
    ))]
    pub target_abv: Option<Decimal>,
    #[validate(range(min = 0, message = "target_ibu must be greater than or equal to 0"))]
    pub target_ibu: Option<i32>,
}
