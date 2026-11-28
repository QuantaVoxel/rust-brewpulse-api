use salvo::prelude::*;

use crate::dtos::health::HealthResponse;
use crate::services;
use crate::{json_ok, JsonResult};

#[endpoint(tags("health"))]
pub async fn health_check() -> JsonResult<HealthResponse> {
    json_ok(services::health::check_health().await?)
}
