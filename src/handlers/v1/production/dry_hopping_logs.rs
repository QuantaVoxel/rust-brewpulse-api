use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::dry_hopping_logs::{
    CreateDryHoppingLogRequest, DryHoppingLogFilterQuery, DryHoppingLogResponse,
    UpdateDryHoppingLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::dry_hopping_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("dry-hopping-logs"))]
pub async fn list_dry_hopping_logs(
    query: PaginationQuery,
    filter: DryHoppingLogFilterQuery,
) -> JsonResult<PaginatedResponse<DryHoppingLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("dry-hopping-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_dry_hopping_log(
    payload: JsonBody<CreateDryHoppingLogRequest>,
    res: &mut Response,
) -> JsonResult<DryHoppingLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("dry-hopping-logs"))]
pub async fn get_dry_hopping_log(id: PathParam<i32>) -> JsonResult<DryHoppingLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("dry-hopping-logs"))]
pub async fn update_dry_hopping_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateDryHoppingLogRequest>,
) -> JsonResult<DryHoppingLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("dry-hopping-logs"))]
pub async fn delete_dry_hopping_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
