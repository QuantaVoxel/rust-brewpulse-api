use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::beer_styles;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BeerStyleResponse {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub category: String,
}

impl From<beer_styles::Model> for BeerStyleResponse {
    fn from(m: beer_styles::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            category: m.category,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct BeerStyleFilterQuery {
    pub category: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBeerStyleRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: String,
    #[validate(
        length(
            min = 1,
            max = 50,
            message = "category must be between 1 and 50 characters"
        ),
        custom(function = "validate_non_blank", message = "category cannot be blank")
    )]
    pub category: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBeerStyleRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 50,
            message = "category must be between 1 and 50 characters"
        ),
        custom(function = "validate_non_blank", message = "category cannot be blank")
    )]
    pub category: Option<String>,
}
