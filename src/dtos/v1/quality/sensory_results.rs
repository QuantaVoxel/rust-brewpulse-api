use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::sensory_results;
use crate::utils::validate_non_blank;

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

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct SensoryResultFilterQuery {
    pub panel_id: Option<i32>,
    pub employee_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateSensoryResultRequest {
    #[validate(range(min = 1, message = "panel_id must be positive"))]
    pub panel_id: i32,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: i32,
    #[validate(range(min = 0, max = 100, message = "score must be between 0 and 100"))]
    pub score: i32,
    #[validate(range(min = 0, max = 100, message = "aroma_score must be between 0 and 100"))]
    pub aroma_score: i32,
    #[validate(range(min = 0, max = 100, message = "flavor_score must be between 0 and 100"))]
    pub flavor_score: i32,
    #[validate(range(
        min = 0,
        max = 100,
        message = "appearance_score must be between 0 and 100"
    ))]
    pub appearance_score: i32,
    #[validate(
        length(min = 1, message = "notes cannot be empty"),
        custom(function = "validate_non_blank", message = "notes cannot be blank")
    )]
    pub notes: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateSensoryResultRequest {
    #[validate(range(min = 1, message = "panel_id must be positive"))]
    pub panel_id: Option<i32>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
    #[validate(range(min = 0, max = 100, message = "score must be between 0 and 100"))]
    pub score: Option<i32>,
    #[validate(range(min = 0, max = 100, message = "aroma_score must be between 0 and 100"))]
    pub aroma_score: Option<i32>,
    #[validate(range(min = 0, max = 100, message = "flavor_score must be between 0 and 100"))]
    pub flavor_score: Option<i32>,
    #[validate(range(
        min = 0,
        max = 100,
        message = "appearance_score must be between 0 and 100"
    ))]
    pub appearance_score: Option<i32>,
    #[validate(
        length(min = 1, message = "notes cannot be empty"),
        custom(function = "validate_non_blank", message = "notes cannot be blank")
    )]
    pub notes: Option<String>,
}
