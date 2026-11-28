use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::maintenance_logs::{
    CreateMaintenanceLogRequest, MaintenanceLogFilterQuery, UpdateMaintenanceLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::maintenance_logs;
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("maintenance-logs"))]
pub async fn list_maintenance_logs(
    query: PaginationQuery,
    filter: MaintenanceLogFilterQuery,
) -> JsonResult<PaginatedResponse<maintenance_logs::Model>> {
    json_ok(services::maintenance_logs::list(&query, &filter).await?)
}

#[endpoint(tags("maintenance-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_maintenance_log(
    payload: JsonBody<CreateMaintenanceLogRequest>,
    res: &mut Response,
) -> JsonResult<maintenance_logs::Model> {
    let model = services::maintenance_logs::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn get_maintenance_log(id: PathParam<i32>) -> JsonResult<maintenance_logs::Model> {
    json_ok(services::maintenance_logs::get(id.into_inner()).await?)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn update_maintenance_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateMaintenanceLogRequest>,
) -> JsonResult<maintenance_logs::Model> {
    json_ok(services::maintenance_logs::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn delete_maintenance_log(id: PathParam<i32>) -> EmptyResult {
    services::maintenance_logs::delete(id.into_inner()).await?;
    empty_ok()
}
