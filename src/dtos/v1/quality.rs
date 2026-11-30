use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

use crate::entities::{lab_tests, sensory_panels, sensory_results};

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

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SensoryResultResponse {
    pub id: i32,
    pub panel_id: i32,
    pub employee_id: i32,
    pub score: i32,
    pub aroma_score: i32,
    pub flavor_score: i32,
    pub appearance_score: i32,
    pub notes: String,
}

impl From<sensory_results::Model> for SensoryResultResponse {
    fn from(m: sensory_results::Model) -> Self {
        Self {
            id: m.id,
            panel_id: m.panel_id,
            employee_id: m.employee_id,
            score: m.score,
            aroma_score: m.aroma_score,
            flavor_score: m.flavor_score,
            appearance_score: m.appearance_score,
            notes: m.notes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SensoryPanelResponse {
    pub id: i32,
    pub batch_id: i32,
    pub panel_date: NaiveDate,
    pub overall_rating: Decimal,
}

impl From<sensory_panels::Model> for SensoryPanelResponse {
    fn from(m: sensory_panels::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            panel_date: m.panel_date,
            overall_rating: m.overall_rating,
        }
    }
}
