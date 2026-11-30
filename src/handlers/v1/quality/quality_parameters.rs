use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::quality::lab_tests::LabTestResponse;
use crate::dtos::v1::quality::quality_parameters::{
    CreateQualityParameterRequest, QualityParameterResponse, UpdateQualityParameterRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::quality::quality_parameters as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("quality-parameters"))]
pub async fn list_quality_parameters(
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<QualityParameterResponse>> {
    json_ok(service::list(&query).await?)
}

#[endpoint(tags("quality-parameters"), status_codes(201, 400, 401, 409))]
pub async fn create_quality_parameter(
    payload: JsonBody<CreateQualityParameterRequest>,
    res: &mut Response,
) -> JsonResult<QualityParameterResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("quality-parameters"))]
pub async fn get_quality_parameter(id: PathParam<i32>) -> JsonResult<QualityParameterResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("quality-parameters"))]
pub async fn update_quality_parameter(
    id: PathParam<i32>,
    payload: JsonBody<UpdateQualityParameterRequest>,
) -> JsonResult<QualityParameterResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("quality-parameters"))]
pub async fn delete_quality_parameter(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("quality-parameters"))]
pub async fn list_quality_parameter_lab_tests(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<LabTestResponse>> {
    json_ok(service::list_lab_tests(id.into_inner(), &query).await?)
}
