use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::customers;
use crate::utils::validate_non_blank;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CustomerResponse {
    pub id: i32,
    pub name: String,
    pub contact_email: String,
    pub shipping_address: String,
    pub billing_address: String,
}

impl From<customers::Model> for CustomerResponse {
    fn from(m: customers::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            contact_email: m.contact_email,
            shipping_address: m.shipping_address,
            billing_address: m.billing_address,
        }
    }
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCustomerRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "contact_email must be between 1 and 100 characters"
        ),
        email(message = "contact_email must be a valid email address")
    )]
    pub contact_email: String,
    #[validate(
        length(
            min = 1,
            max = 255,
            message = "shipping_address must be between 1 and 255 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "shipping_address cannot be blank"
        )
    )]
    pub shipping_address: String,
    #[validate(
        length(
            min = 1,
            max = 255,
            message = "billing_address must be between 1 and 255 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "billing_address cannot be blank"
        )
    )]
    pub billing_address: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateCustomerRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "contact_email must be between 1 and 100 characters"
        ),
        email(message = "contact_email must be a valid email address")
    )]
    pub contact_email: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 255,
            message = "shipping_address must be between 1 and 255 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "shipping_address cannot be blank"
        )
    )]
    pub shipping_address: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 255,
            message = "billing_address must be between 1 and 255 characters"
        ),
        custom(
            function = "validate_non_blank",
            message = "billing_address cannot be blank"
        )
    )]
    pub billing_address: Option<String>,
}
