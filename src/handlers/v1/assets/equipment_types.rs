use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::assets::equipment::EquipmentResponse;
use crate::dtos::v1::assets::equipment_types::{
    CreateEquipmentTypeRequest, EquipmentTypeResponse, UpdateEquipmentTypeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::assets::equipment_types as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("equipment-types"))]
pub async fn list_equipment_types(
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<EquipmentTypeResponse>> {
    json_ok(service::list(&query).await?)
}

#[endpoint(tags("equipment-types"), status_codes(201, 400, 401, 409))]
pub async fn create_equipment_type(
    payload: JsonBody<CreateEquipmentTypeRequest>,
    res: &mut Response,
) -> JsonResult<EquipmentTypeResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("equipment-types"))]
pub async fn get_equipment_type(id: PathParam<i32>) -> JsonResult<EquipmentTypeResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("equipment-types"))]
pub async fn update_equipment_type(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEquipmentTypeRequest>,
) -> JsonResult<EquipmentTypeResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("equipment-types"))]
pub async fn delete_equipment_type(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("equipment-types"))]
pub async fn list_equipment_type_equipment(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<EquipmentResponse>> {
    json_ok(service::list_equipment(id.into_inner(), &query).await?)
}
