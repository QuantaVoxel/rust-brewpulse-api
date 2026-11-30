use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::fermentation_logs::{
    BulkCreateFermentationLogsRequest, BulkCreateFermentationLogsResponse,
    CreateFermentationLogRequest, FermentationLogFilterQuery, FermentationLogResponse,
    UpdateFermentationLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::fermentation_logs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("fermentation-logs"))]
pub async fn list_fermentation_logs(
    query: PaginationQuery,
    filter: FermentationLogFilterQuery,
) -> JsonResult<PaginatedResponse<FermentationLogResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("fermentation-logs"), status_codes(201, 400, 401, 409))]
pub async fn create_fermentation_log(
    payload: JsonBody<CreateFermentationLogRequest>,
    res: &mut Response,
) -> JsonResult<FermentationLogResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("fermentation-logs"), status_codes(201, 400, 401, 409))]
pub async fn bulk_create_fermentation_logs(
    payload: JsonBody<BulkCreateFermentationLogsRequest>,
    res: &mut Response,
) -> JsonResult<BulkCreateFermentationLogsResponse> {
    let created = service::create_bulk(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("fermentation-logs"))]
pub async fn get_fermentation_log(id: PathParam<i32>) -> JsonResult<FermentationLogResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("fermentation-logs"))]
pub async fn update_fermentation_log(
    id: PathParam<i32>,
    payload: JsonBody<UpdateFermentationLogRequest>,
) -> JsonResult<FermentationLogResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("fermentation-logs"))]
pub async fn delete_fermentation_log(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
