use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::employees;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EmployeeResponse {
    pub id: i32,
    pub department_id: i32,
    pub first_name: String,
    pub last_name: String,
    pub role: String,
}

impl From<employees::Model> for EmployeeResponse {
    fn from(m: employees::Model) -> Self {
        Self {
            id: m.id,
            department_id: m.department_id,
            first_name: m.first_name,
            last_name: m.last_name,
            role: m.role,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct EmployeeFilterQuery {
    pub department_id: Option<i32>,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateEmployeeRequest {
    #[validate(range(min = 1, message = "department_id must be positive"))]
    pub department_id: i32,
    #[validate(
        length(min = 1, max = 50, message = "first_name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "first_name cannot be blank")
    )]
    pub first_name: String,
    #[validate(
        length(min = 1, max = 50, message = "last_name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "last_name cannot be blank")
    )]
    pub last_name: String,
    #[validate(
        length(min = 1, max = 100, message = "role must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "role cannot be blank")
    )]
    pub role: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateEmployeeRequest {
    #[validate(range(min = 1, message = "department_id must be positive"))]
    pub department_id: Option<i32>,
    #[validate(
        length(min = 1, max = 50, message = "first_name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "first_name cannot be blank")
    )]
    pub first_name: Option<String>,
    #[validate(
        length(min = 1, max = 50, message = "last_name must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "last_name cannot be blank")
    )]
    pub last_name: Option<String>,
    #[validate(
        length(min = 1, max = 100, message = "role must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "role cannot be blank")
    )]
    pub role: Option<String>,
}
