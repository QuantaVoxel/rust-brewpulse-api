use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::suppliers;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SupplierResponse {
    pub id: i32,
    pub name: String,
    pub contact_name: String,
    pub email: String,
    pub phone: String,
}

impl From<suppliers::Model> for SupplierResponse {
    fn from(m: suppliers::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            contact_name: m.contact_name,
            email: m.email,
            phone: m.phone,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct SupplierFilterQuery {
    pub name: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSupplierRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "contact_name must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "contact_name cannot be blank")
    )]
    pub contact_name: String,
    #[validate(
        length(min = 1, max = 100, message = "email must be between 1 and 100 characters"),
        email(message = "email must be a valid email address")
    )]
    pub email: String,
    #[validate(
        length(min = 1, max = 50, message = "phone must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "phone cannot be blank")
    )]
    pub phone: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSupplierRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "contact_name must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "contact_name cannot be blank")
    )]
    pub contact_name: Option<String>,
    #[validate(
        length(min = 1, max = 100, message = "email must be between 1 and 100 characters"),
        email(message = "email must be a valid email address")
    )]
    pub email: Option<String>,
    #[validate(
        length(min = 1, max = 50, message = "phone must be between 1 and 50 characters"),
        custom(function = "validate_non_blank", message = "phone cannot be blank")
    )]
    pub phone: Option<String>,
}
