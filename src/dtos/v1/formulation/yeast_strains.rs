use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::yeast_strains;
use crate::utils::{validate_non_blank, validate_percentage_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct YeastStrainResponse {
    pub id: i32,
    pub name: String,
    pub supplier: String,
    pub attenuation_rate: Decimal,
    pub flocculation: String,
}

impl From<yeast_strains::Model> for YeastStrainResponse {
    fn from(m: yeast_strains::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            supplier: m.supplier,
            attenuation_rate: m.attenuation_rate,
            flocculation: m.flocculation,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct YeastStrainFilterQuery {
    pub supplier: Option<String>,
    pub flocculation: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateYeastStrainRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: String,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "supplier must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "supplier cannot be blank")
    )]
    pub supplier: String,
    #[validate(custom(
        function = "validate_percentage_decimal",
        message = "attenuation_rate must be between 0 and 99.99"
    ))]
    pub attenuation_rate: Decimal,
    #[validate(
        length(
            min = 1,
            max = 50,
            message = "flocculation must be between 1 and 50 characters"
        ),
        custom(function = "validate_non_blank", message = "flocculation cannot be blank")
    )]
    pub flocculation: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateYeastStrainRequest {
    #[validate(
        length(min = 1, max = 100, message = "name must be between 1 and 100 characters"),
        custom(function = "validate_non_blank", message = "name cannot be blank")
    )]
    pub name: Option<String>,
    #[validate(
        length(
            min = 1,
            max = 100,
            message = "supplier must be between 1 and 100 characters"
        ),
        custom(function = "validate_non_blank", message = "supplier cannot be blank")
    )]
    pub supplier: Option<String>,
    #[validate(custom(
        function = "validate_percentage_decimal",
        message = "attenuation_rate must be between 0 and 99.99"
    ))]
    pub attenuation_rate: Option<Decimal>,
    #[validate(
        length(
            min = 1,
            max = 50,
            message = "flocculation must be between 1 and 50 characters"
        ),
        custom(function = "validate_non_blank", message = "flocculation cannot be blank")
    )]
    pub flocculation: Option<String>,
}
