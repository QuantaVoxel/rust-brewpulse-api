use chrono::NaiveDate;
use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::entities::yeast_generations;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct YeastGenerationResponse {
    pub id: i32,
    pub yeast_strain_id: i32,
    pub generation_number: i32,
    pub harvest_date: NaiveDate,
}

impl From<yeast_generations::Model> for YeastGenerationResponse {
    fn from(m: yeast_generations::Model) -> Self {
        Self {
            id: m.id,
            yeast_strain_id: m.yeast_strain_id,
            generation_number: m.generation_number,
            harvest_date: m.harvest_date,
        }
    }
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct YeastGenerationFilterQuery {
    pub yeast_strain_id: Option<i32>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateYeastGenerationRequest {
    #[validate(range(min = 1, message = "yeast_strain_id must be positive"))]
    pub yeast_strain_id: i32,
    #[validate(range(
        min = 0,
        message = "generation_number must be greater than or equal to 0"
    ))]
    pub generation_number: i32,
    pub harvest_date: NaiveDate,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateYeastGenerationRequest {
    #[validate(range(min = 1, message = "yeast_strain_id must be positive"))]
    pub yeast_strain_id: Option<i32>,
    #[validate(range(
        min = 0,
        message = "generation_number must be greater than or equal to 0"
    ))]
    pub generation_number: Option<i32>,
    pub harvest_date: Option<NaiveDate>,
}
