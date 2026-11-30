use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::packaging::packaged_inventory::PackagedInventoryResponse;
use crate::dtos::v1::packaging::packaging_runs::{
    CreatePackagingRunRequest, PackagingRunFilterQuery, PackagingRunResponse,
    UpdatePackagingRunRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::packaging::packaging_runs as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("packaging-runs"))]
pub async fn list_packaging_runs(
    query: PaginationQuery,
    filter: PackagingRunFilterQuery,
) -> JsonResult<PaginatedResponse<PackagingRunResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("packaging-runs"), status_codes(201, 400, 401, 409))]
pub async fn create_packaging_run(
    payload: JsonBody<CreatePackagingRunRequest>,
    res: &mut Response,
) -> JsonResult<PackagingRunResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("packaging-runs"))]
pub async fn get_packaging_run(id: PathParam<i32>) -> JsonResult<PackagingRunResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("packaging-runs"))]
pub async fn update_packaging_run(
    id: PathParam<i32>,
    payload: JsonBody<UpdatePackagingRunRequest>,
) -> JsonResult<PackagingRunResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("packaging-runs"))]
pub async fn delete_packaging_run(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("packaging-runs"))]
pub async fn list_packaging_run_inventories(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<PackagedInventoryResponse>> {
    json_ok(service::list_packaged_inventories(id.into_inner(), &query).await?)
}
