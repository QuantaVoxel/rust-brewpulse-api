use chrono::NaiveDate;
use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};

use crate::entities::packaging_runs;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PackagingRunResponse {
    pub id: i32,
    pub batch_id: i32,
    pub packaging_type_id: i32,
    pub run_date: NaiveDate,
    pub quantity_packaged: i32,
}

impl From<packaging_runs::Model> for PackagingRunResponse {
    fn from(m: packaging_runs::Model) -> Self {
        Self {
            id: m.id,
            batch_id: m.batch_id,
            packaging_type_id: m.packaging_type_id,
            run_date: m.run_date,
            quantity_packaged: m.quantity_packaged,
        }
    }
}
