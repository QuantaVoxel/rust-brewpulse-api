use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::lab_tests;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct LabTestResponse {
    pub id: i32,
    pub batch_id: i32,
    pub parameter_id: i32,
    pub tester_id: i32,
    pub test_date: NaiveDateTime,
    pub measured_value: Decimal,
    pub passed: bool,
}

impl From<lab_tests::Model> for LabTestResponse {
    fn from(m: lab_tests::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            parameter_id: m.parameter_id,
            tester_id: m.tester_id,
            test_date: m.test_date,
            measured_value: m.measured_value,
            passed: m.passed,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct LabTestFilterQuery {
    pub batch_id: Option<i32>,
    pub parameter_id: Option<i32>,
    pub tester_id: Option<i32>,
    pub passed: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateLabTestRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: i32,
    #[validate(range(min = 1, message = "parameter_id must be positive"))]
    pub parameter_id: i32,
    #[validate(range(min = 1, message = "tester_id must be positive"))]
    pub tester_id: i32,
    pub test_date: NaiveDateTime,
    pub measured_value: Decimal,
    pub passed: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateLabTestRequest {
    #[validate(range(min = 1, message = "batch_id must be positive"))]
    pub batch_id: Option<i32>,
    #[validate(range(min = 1, message = "parameter_id must be positive"))]
    pub parameter_id: Option<i32>,
    #[validate(range(min = 1, message = "tester_id must be positive"))]
    pub tester_id: Option<i32>,
    pub test_date: Option<NaiveDateTime>,
    pub measured_value: Option<Decimal>,
    pub passed: Option<bool>,
}
