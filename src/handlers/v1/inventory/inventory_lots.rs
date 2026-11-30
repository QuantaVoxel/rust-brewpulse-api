use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::inventory::inventory_lots::{
    CreateInventoryLotRequest, ExpiringLotQuery, InventoryLotFilterQuery, InventoryLotResponse,
    UpdateInventoryLotRequest,
};
use crate::dtos::v1::production::DryHoppingLogResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::inventory::inventory_lots as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("inventory-lots"))]
pub async fn list_inventory_lots(
    query: PaginationQuery,
    filter: InventoryLotFilterQuery,
) -> JsonResult<PaginatedResponse<InventoryLotResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("inventory-lots"))]
pub async fn list_expiring_inventory_lots(
    query: PaginationQuery,
    filter: ExpiringLotQuery,
) -> JsonResult<PaginatedResponse<InventoryLotResponse>> {
    json_ok(service::list_expiring(&query, &filter).await?)
}

#[endpoint(tags("inventory-lots"), status_codes(201, 400, 401, 409))]
pub async fn create_inventory_lot(
    payload: JsonBody<CreateInventoryLotRequest>,
    res: &mut Response,
) -> JsonResult<InventoryLotResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("inventory-lots"))]
pub async fn get_inventory_lot(id: PathParam<i32>) -> JsonResult<InventoryLotResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("inventory-lots"))]
pub async fn update_inventory_lot(
    id: PathParam<i32>,
    payload: JsonBody<UpdateInventoryLotRequest>,
) -> JsonResult<InventoryLotResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("inventory-lots"))]
pub async fn delete_inventory_lot(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("inventory-lots"))]
pub async fn list_inventory_lot_dry_hopping_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<DryHoppingLogResponse>> {
    json_ok(service::list_dry_hopping_logs(id.into_inner(), &query).await?)
}
