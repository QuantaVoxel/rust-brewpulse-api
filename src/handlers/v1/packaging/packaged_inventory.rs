use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::packaging::packaged_inventory::{
    CreatePackagedInventoryRequest, PackagedInventoryFilterQuery, PackagedInventoryResponse,
    UpdatePackagedInventoryRequest,
};
use crate::dtos::v1::sales::sales_order_items::SalesOrderItemResponse;
use crate::dtos::v1::traceability::PackagedInventoryTraceResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::packaging::packaged_inventory as service;
use crate::services::v1::traceability as trace_service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("packaged-inventory"))]
pub async fn list_packaged_inventory(
    query: PaginationQuery,
    filter: PackagedInventoryFilterQuery,
) -> JsonResult<PaginatedResponse<PackagedInventoryResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("packaged-inventory"), status_codes(201, 400, 401, 409))]
pub async fn create_packaged_inventory(
    payload: JsonBody<CreatePackagedInventoryRequest>,
    res: &mut Response,
) -> JsonResult<PackagedInventoryResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("packaged-inventory"))]
pub async fn get_packaged_inventory(id: PathParam<i32>) -> JsonResult<PackagedInventoryResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("packaged-inventory"))]
pub async fn update_packaged_inventory(
    id: PathParam<i32>,
    payload: JsonBody<UpdatePackagedInventoryRequest>,
) -> JsonResult<PackagedInventoryResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("packaged-inventory"))]
pub async fn delete_packaged_inventory(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("packaged-inventory"))]
pub async fn list_packaged_inventory_order_items(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SalesOrderItemResponse>> {
    json_ok(service::list_sales_order_items(id.into_inner(), &query).await?)
}

#[endpoint(tags("packaged-inventory"))]
pub async fn trace_packaged_inventory(
    id: PathParam<i32>,
) -> JsonResult<PackagedInventoryTraceResponse> {
    json_ok(trace_service::get_packaged_inventory_trace(id.into_inner()).await?)
}
