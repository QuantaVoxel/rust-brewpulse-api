use salvo::http::StatusError;
use salvo::prelude::*;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use serde::Serialize;

use crate::{db, json_ok, AppError, JsonResult};

#[derive(Serialize, ToSchema, Debug)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
}

#[endpoint(tags("health"))]
pub async fn health_check() -> JsonResult<HealthResponse> {
    let conn = db::pool();
    conn.query_one(Statement::from_string(DbBackend::Postgres, "SELECT 1"))
        .await
        .map_err(|err| {
            tracing::error!(error = ?err, "health check database query failed");
            AppError::HttpStatus(
                StatusError::service_unavailable()
                    .brief("Database connectivity check failed"),
            )
        })?;

    json_ok(HealthResponse {
        status: "ok".to_owned(),
        database: "ok".to_owned(),
    })
}
