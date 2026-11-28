use salvo::oapi::{ToParameters, ToSchema};
use serde::Deserialize;
use validator::Validate;

use crate::utils::validate_non_blank;

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct DepartmentFilterQuery {
    pub brewery_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateDepartmentRequest {
    #[validate(range(min = 1, message = "brewery_id must be positive"))]
    pub brewery_id: i32,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateDepartmentRequest {
    #[validate(range(min = 1, message = "brewery_id must be positive"))]
    pub brewery_id: Option<i32>,
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
}
