use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::breweries;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BreweryResponse {
    pub id: i32,
    pub name: String,
    pub address: String,
    pub city: String,
    pub state: String,
}

impl From<breweries::Model> for BreweryResponse {
    fn from(m: breweries::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            address: m.address,
            city: m.city,
            state: m.state,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct BreweryFilterQuery {
    pub city: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBreweryRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(min = 1, max = 255, message = "address must be between 1 and 255 characters"),
        custom(function = "validate_non_blank", message = "address cannot be blank")
    )]
    pub address: String,
    #[validate(
        length(min = 1, max = 100, message = "city must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "city cannot be blank")
    )]
    pub city: String,
    #[validate(
        length(min = 1, max = 50, message = "state must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "state cannot be blank")
    )]
    pub state: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBreweryRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(min = 1, max = 255, message = "address must be between 1 and 255 characters"),
        custom(function = "validate_non_blank", message = "address cannot be blank")
    )]
    pub address: Option<String>,
    #[validate(
        length(min = 1, max = 100, message = "city must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "city cannot be blank")
    )]
    pub city: Option<String>,
    #[validate(
        length(min = 1, max = 50, message = "state must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "state cannot be blank")
    )]
    pub state: Option<String>,
}
