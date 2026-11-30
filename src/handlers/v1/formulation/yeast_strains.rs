use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::formulation::yeast_generations::YeastGenerationResponse;
use crate::dtos::v1::formulation::yeast_strains::{
    CreateYeastStrainRequest, UpdateYeastStrainRequest, YeastStrainFilterQuery,
    YeastStrainResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::formulation::yeast_strains as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("yeast-strains"))]
pub async fn list_yeast_strains(
    query: PaginationQuery,
    filter: YeastStrainFilterQuery,
) -> JsonResult<PaginatedResponse<YeastStrainResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("yeast-strains"), status_codes(201, 400, 401, 409))]
pub async fn create_yeast_strain(
    payload: JsonBody<CreateYeastStrainRequest>,
    res: &mut Response,
) -> JsonResult<YeastStrainResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("yeast-strains"))]
pub async fn get_yeast_strain(id: PathParam<i32>) -> JsonResult<YeastStrainResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("yeast-strains"))]
pub async fn update_yeast_strain(
    id: PathParam<i32>,
    payload: JsonBody<UpdateYeastStrainRequest>,
) -> JsonResult<YeastStrainResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("yeast-strains"))]
pub async fn delete_yeast_strain(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("yeast-strains"))]
pub async fn list_yeast_strain_generations(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<YeastGenerationResponse>> {
    json_ok(service::list_yeast_generations(id.into_inner(), &query).await?)
}
