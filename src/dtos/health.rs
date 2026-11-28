use salvo::oapi::ToSchema;
use serde::Serialize;

#[derive(Serialize, ToSchema, Debug)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
}
