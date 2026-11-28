use salvo::http::StatusError;
use sea_orm::{ConnectionTrait, DbBackend, Statement};

use crate::dtos::health::HealthResponse;
use crate::{db, AppError, AppResult};

pub async fn check_health() -> AppResult<HealthResponse> {
    let conn = db::pool();
    conn.query_one(Statement::from_string(DbBackend::Postgres, "SELECT 1"))
        .await
        .map_err(|err| {
            tracing::error!(error = ?err, "health check database query failed");
            AppError::HttpStatus(
                StatusError::service_unavailable().brief("Database connectivity check failed"),
            )
        })?;

    Ok(HealthResponse {
        status: "ok".to_owned(),
        database: "ok".to_owned(),
    })
}
