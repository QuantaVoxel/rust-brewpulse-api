use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::bright_tank_logs::{
    BrightTankLogFilterQuery, BrightTankLogResponse, CreateBrightTankLogRequest,
    UpdateBrightTankLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::bright_tank_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("bright-tank-logs"))]
pub async fn list_bright_tank_logs(
    query: PaginationQuery,
    filter: BrightTankLogFilterQuery,
) -> JsonResult<PaginatedResponse<BrightTankLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("bright-tank-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_bright_tank_log(
    payload: JsonBody<CreateBrightTankLogRequest>,
    res: &mut Response,
) -> JsonResult<BrightTankLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("bright-tank-logs"))]
pub async fn get_bright_tank_log(id: PathParam<i32>) -> JsonResult<BrightTankLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("bright-tank-logs"))]
pub async fn update_bright_tank_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBrightTankLogRequest>,
) -> JsonResult<BrightTankLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("bright-tank-logs"))]
pub async fn delete_bright_tank_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
