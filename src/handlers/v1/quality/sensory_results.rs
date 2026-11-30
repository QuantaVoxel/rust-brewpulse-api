use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::quality::sensory_results::{
    CreateSensoryResultRequest, SensoryResultFilterQuery, SensoryResultResponse,
    UpdateSensoryResultRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::quality::sensory_results as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("sensory-results"))]
pub async fn list_sensory_results(
    query: PaginationQuery,
    filter: SensoryResultFilterQuery,
) -> JsonResult<PaginatedResponse<SensoryResultResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("sensory-results"), status_codes(201, 400, 401, 409))]
pub async fn create_sensory_result(
    payload: JsonBody<CreateSensoryResultRequest>,
    res: &mut Response,
) -> JsonResult<SensoryResultResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("sensory-results"))]
pub async fn get_sensory_result(id: PathParam<i32>) -> JsonResult<SensoryResultResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("sensory-results"))]
pub async fn update_sensory_result(
    id: PathParam<i32>,
    payload: JsonBody<UpdateSensoryResultRequest>,
) -> JsonResult<SensoryResultResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("sensory-results"))]
pub async fn delete_sensory_result(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
