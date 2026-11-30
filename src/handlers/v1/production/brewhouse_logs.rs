use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::brewhouse_logs::{
    BrewhouseLogFilterQuery, BrewhouseLogResponse, CreateBrewhouseLogRequest,
    UpdateBrewhouseLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::brewhouse_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("brewhouse-logs"))]
pub async fn list_brewhouse_logs(
    query: PaginationQuery,
    filter: BrewhouseLogFilterQuery,
) -> JsonResult<PaginatedResponse<BrewhouseLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("brewhouse-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_brewhouse_log(
    payload: JsonBody<CreateBrewhouseLogRequest>,
    res: &mut Response,
) -> JsonResult<BrewhouseLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("brewhouse-logs"))]
pub async fn get_brewhouse_log(id: PathParam<i32>) -> JsonResult<BrewhouseLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("brewhouse-logs"))]
pub async fn update_brewhouse_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBrewhouseLogRequest>,
) -> JsonResult<BrewhouseLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("brewhouse-logs"))]
pub async fn delete_brewhouse_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
