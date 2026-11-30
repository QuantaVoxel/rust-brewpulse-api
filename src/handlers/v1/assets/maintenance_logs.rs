use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::assets::maintenance_logs::{
    CreateMaintenanceLogRequest, MaintenanceLogFilterQuery, MaintenanceLogResponse,
    UpdateMaintenanceLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::assets::maintenance_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("maintenance-logs"))]
pub async fn list_maintenance_logs(
    query: PaginationQuery,
    filter: MaintenanceLogFilterQuery,
) -> JsonResult<PaginatedResponse<MaintenanceLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("maintenance-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_maintenance_log(
    payload: JsonBody<CreateMaintenanceLogRequest>,
    res: &mut Response,
) -> JsonResult<MaintenanceLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn get_maintenance_log(id: PathParam<i32>) -> JsonResult<MaintenanceLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn update_maintenance_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateMaintenanceLogRequest>,
) -> JsonResult<MaintenanceLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("maintenance-logs"))]
pub async fn delete_maintenance_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
