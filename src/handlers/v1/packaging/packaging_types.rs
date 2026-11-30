use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::packaging::packaging_runs::PackagingRunResponse;
use crate::dtos::v1::packaging::packaging_types::{
    CreatePackagingTypeRequest, PackagingTypeResponse, UpdatePackagingTypeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::packaging::packaging_types as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("packaging-types"))]
pub async fn list_packaging_types(
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<PackagingTypeResponse>> {
    json_ok(service::list(&query).await?)
}

#[endpoint(tags("packaging-types"), status_codes(201, 400, 401, 409))]
pub async fn create_packaging_type(
    payload: JsonBody<CreatePackagingTypeRequest>,
    res: &mut Response,
) -> JsonResult<PackagingTypeResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("packaging-types"))]
pub async fn get_packaging_type(id: PathParam<i32>) -> JsonResult<PackagingTypeResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("packaging-types"))]
pub async fn update_packaging_type(
    id: PathParam<i32>,
    payload: JsonBody<UpdatePackagingTypeRequest>,
) -> JsonResult<PackagingTypeResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("packaging-types"))]
pub async fn delete_packaging_type(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("packaging-types"))]
pub async fn list_packaging_type_runs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<PackagingRunResponse>> {
    json_ok(service::list_packaging_runs(id.into_inner(), &query).await?)
}
