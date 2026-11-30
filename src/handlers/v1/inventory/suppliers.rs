use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::inventory::inventory_lots::InventoryLotResponse;
use crate::dtos::v1::inventory::suppliers::{
    CreateSupplierRequest, SupplierFilterQuery, SupplierResponse, UpdateSupplierRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::inventory::suppliers as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("suppliers"))]
pub async fn list_suppliers(
    query: PaginationQuery,
    filter: SupplierFilterQuery,
) -> JsonResult<PaginatedResponse<SupplierResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("suppliers"), status_codes(201, 400, 401, 409))]
pub async fn create_supplier(
    payload: JsonBody<CreateSupplierRequest>,
    res: &mut Response,
) -> JsonResult<SupplierResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("suppliers"))]
pub async fn get_supplier(id: PathParam<i32>) -> JsonResult<SupplierResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("suppliers"))]
pub async fn update_supplier(
    id: PathParam<i32>,
    payload: JsonBody<UpdateSupplierRequest>,
) -> JsonResult<SupplierResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("suppliers"))]
pub async fn delete_supplier(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("suppliers"))]
pub async fn list_supplier_inventory_lots(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<InventoryLotResponse>> {
    json_ok(service::list_inventory_lots(id.into_inner(), &query).await?)
}
