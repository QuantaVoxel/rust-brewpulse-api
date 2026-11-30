use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::waste_logs::{
    CreateWasteLogRequest, UpdateWasteLogRequest, WasteLogFilterQuery, WasteLogResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::waste_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("waste-logs"))]
pub async fn list_waste_logs(
    query: PaginationQuery,
    filter: WasteLogFilterQuery,
) -> JsonResult<PaginatedResponse<WasteLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("waste-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_waste_log(
    payload: JsonBody<CreateWasteLogRequest>,
    res: &mut Response,
) -> JsonResult<WasteLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("waste-logs"))]
pub async fn get_waste_log(id: PathParam<i32>) -> JsonResult<WasteLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("waste-logs"))]
pub async fn update_waste_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateWasteLogRequest>,
) -> JsonResult<WasteLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("waste-logs"))]
pub async fn delete_waste_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
