use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::equipment::{CreateEquipmentRequest, EquipmentFilterQuery, UpdateEquipmentRequest};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{bright_tank_logs, equipment, fermentation_logs, maintenance_logs};
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("equipment"))]
pub async fn list_equipment(
    query: PaginationQuery,
    filter: EquipmentFilterQuery,
) -> JsonResult<PaginatedResponse<equipment::Model>> {
    json_ok(services::equipment::list(&query, &filter).await?)
}

#[endpoint(tags("equipment"), status_codes(201, 400, 401, 409))]
pub async fn create_equipment(
    payload: JsonBody<CreateEquipmentRequest>,
    res: &mut Response,
) -> JsonResult<equipment::Model> {
    let model = services::equipment::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("equipment"))]
pub async fn get_equipment(id: PathParam<i32>) -> JsonResult<equipment::Model> {
    json_ok(services::equipment::get(id.into_inner()).await?)
}

#[endpoint(tags("equipment"))]
pub async fn update_equipment(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEquipmentRequest>,
) -> JsonResult<equipment::Model> {
    json_ok(services::equipment::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("equipment"))]
pub async fn delete_equipment(id: PathParam<i32>) -> EmptyResult {
    services::equipment::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_fermentation_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<fermentation_logs::Model>> {
    json_ok(services::equipment::list_fermentation_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_bright_tank_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<bright_tank_logs::Model>> {
    json_ok(services::equipment::list_bright_tank_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("equipment"))]
pub async fn list_equipment_maintenance_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<maintenance_logs::Model>> {
    json_ok(services::equipment::list_maintenance_logs(id.into_inner(), &query).await?)
}
