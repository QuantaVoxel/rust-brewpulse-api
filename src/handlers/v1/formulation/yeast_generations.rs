use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::BatchResponse;
use crate::dtos::v1::formulation::yeast_generations::{
    CreateYeastGenerationRequest, UpdateYeastGenerationRequest, YeastGenerationFilterQuery,
    YeastGenerationResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::formulation::yeast_generations as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("yeast-generations"))]
pub async fn list_yeast_generations(
    query: PaginationQuery,
    filter: YeastGenerationFilterQuery,
) -> JsonResult<PaginatedResponse<YeastGenerationResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("yeast-generations"), status_codes(201, 400, 401, 409))]
pub async fn create_yeast_generation(
    payload: JsonBody<CreateYeastGenerationRequest>,
    res: &mut Response,
) -> JsonResult<YeastGenerationResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("yeast-generations"))]
pub async fn get_yeast_generation(id: PathParam<i32>) -> JsonResult<YeastGenerationResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("yeast-generations"))]
pub async fn update_yeast_generation(
    id: PathParam<i32>,
    payload: JsonBody<UpdateYeastGenerationRequest>,
) -> JsonResult<YeastGenerationResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("yeast-generations"))]
pub async fn delete_yeast_generation(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("yeast-generations"))]
pub async fn list_yeast_generation_batches(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<BatchResponse>> {
    json_ok(service::list_batches(id.into_inner(), &query).await?)
}
