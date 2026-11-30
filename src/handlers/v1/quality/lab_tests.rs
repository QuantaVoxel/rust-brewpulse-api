use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::quality::lab_tests::{
    CreateLabTestRequest, LabTestFilterQuery, LabTestResponse, UpdateLabTestRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::quality::lab_tests as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("lab-tests"))]
pub async fn list_lab_tests(
    query: PaginationQuery,
    filter: LabTestFilterQuery,
) -> JsonResult<PaginatedResponse<LabTestResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("lab-tests"), status_codes(201, 400, 401, 409))]
pub async fn create_lab_test(
    payload: JsonBody<CreateLabTestRequest>,
    res: &mut Response,
) -> JsonResult<LabTestResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("lab-tests"))]
pub async fn get_lab_test(id: PathParam<i32>) -> JsonResult<LabTestResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("lab-tests"))]
pub async fn update_lab_test(
    id: PathParam<i32>,
    payload: JsonBody<UpdateLabTestRequest>,
) -> JsonResult<LabTestResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("lab-tests"))]
pub async fn delete_lab_test(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
