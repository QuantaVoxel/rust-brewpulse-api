use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::brewhouse_logs;
use crate::utils::{validate_gravity_decimal, validate_ph_decimal, validate_temperature_decimal};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BrewhouseLogResponse {
    pub id: i32,
    pub batch_id: i32,
    pub mash_temperature: Decimal,
    pub mash_ph: Decimal,
    pub boil_time_minutes: i32,
    pub pre_boil_gravity: Decimal,
}

impl From<brewhouse_logs::Model> for BrewhouseLogResponse {
    fn from(m: brewhouse_logs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            mash_temperature: m.mash_temperature,
            mash_ph: m.mash_ph,
            boil_time_minutes: m.boil_time_minutes,
            pre_boil_gravity: m.pre_boil_gravity,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct BrewhouseLogFilterQuery {
    pub batch_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBrewhouseLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(custom(
        function = "validate_temperature_decimal",
        message = "mash_temperature must be between -999.99 and 999.99"
    ))]
    pub mash_temperature: Decimal,
    #[validate(custom(
        function = "validate_ph_decimal",
        message = "mash_ph must be between 0 and 9.99"
    ))]
    pub mash_ph: Decimal,
    #[validate(range(min = 0, message = "boil_time_minutes must be greater than or equal to 0"))]
    pub boil_time_minutes: i32,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "pre_boil_gravity must be greater than 0 and less than 10"
    ))]
    pub pre_boil_gravity: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBrewhouseLogRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(custom(
        function = "validate_temperature_decimal",
        message = "mash_temperature must be between -999.99 and 999.99"
    ))]
    pub mash_temperature: Option<Decimal>,
    #[validate(custom(
        function = "validate_ph_decimal",
        message = "mash_ph must be between 0 and 9.99"
    ))]
    pub mash_ph: Option<Decimal>,
    #[validate(range(min = 0, message = "boil_time_minutes must be greater than or equal to 0"))]
    pub boil_time_minutes: Option<i32>,
    #[validate(custom(
        function = "validate_gravity_decimal",
        message = "pre_boil_gravity must be greater than 0 and less than 10"
    ))]
    pub pre_boil_gravity: Option<Decimal>,
}
