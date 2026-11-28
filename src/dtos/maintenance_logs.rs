use chrono::NaiveDate;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::Deserialize;
use validator::Validate;

use crate::utils::{validate_non_blank, validate_non_negative_decimal};

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct MaintenanceLogFilterQuery {
    pub equipment_id: Option<i32>,
    pub employee_id: Option<i32>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateMaintenanceLogRequest {
    #[validate(range(min = 1, message = "equipment_id must be positive"))]
    pub equipment_id: i32,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: i32,
    pub maintenance_date: NaiveDate,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: String,
    #[validate(custom(
        function = "validate_non_negative_decimal",
        message = "cost must be greater than or equal to 0"
    ))]
    pub cost: Decimal,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateMaintenanceLogRequest {
    #[validate(range(min = 1, message = "equipment_id must be positive"))]
    pub equipment_id: Option<i32>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
    pub maintenance_date: Option<NaiveDate>,
    #[validate(
        length(min = 1, message = "description cannot be empty"),
        custom(function = "validate_non_blank", message = "description cannot be blank")
    )]
    pub description: Option<String>,
    #[validate(custom(
        function = "validate_non_negative_decimal",
        message = "cost must be greater than or equal to 0"
    ))]
    pub cost: Option<Decimal>,
}
