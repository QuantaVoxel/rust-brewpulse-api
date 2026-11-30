use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::assets::equipment::{
    CreateEquipmentRequest, EquipmentFilterQuery, EquipmentResponse, UpdateEquipmentRequest,
};
use crate::dtos::v1::assets::maintenance_logs::MaintenanceLogResponse;
use crate::dtos::v1::production::{BrightTankLogResponse, FermentationLogResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::assets::equipment as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("equipment"))]
pub async fn list_equipment(
    query: PaginationQuery,
    filter: EquipmentFilterQuery,
) -> JsonResult<PaginatedResponse<EquipmentResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("equipment"), status_codes(201, 400, 401, 409))]
pub async fn create_equipment(
    payload: JsonBody<CreateEquipmentRequest>,
    res: &mut Response,
) -> JsonResult<EquipmentResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("equipment"))]
pub async fn get_equipment(id: PathParam<i32>) -> JsonResult<EquipmentResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("equipment"))]
pub async fn update_equipment(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEquipmentRequest>,
) -> JsonResult<EquipmentResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("equipment"))]
pub async fn delete_equipment(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_fermentation_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<FermentationLogResponse>> {
    json_ok(service::list_fermentation_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_bright_tank_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<BrightTankLogResponse>> {
    json_ok(service::list_bright_tank_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_maintenance_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<MaintenanceLogResponse>> {
    json_ok(service::list_maintenance_logs(id.into_inner(), &query).await?)
}
