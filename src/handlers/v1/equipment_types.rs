use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::equipment_types::{CreateEquipmentTypeRequest, UpdateEquipmentTypeRequest};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{equipment, equipment_types};
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("equipment-types"))]
pub async fn list_equipment_types(
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<equipment_types::Model>> {
    json_ok(services::equipment_types::list(&query).await?)
}

#[endpoint(tags("equipment-types"), status_codes(201, 400, 401, 409))]
pub async fn create_equipment_type(
    payload: JsonBody<CreateEquipmentTypeRequest>,
    res: &mut Response,
) -> JsonResult<equipment_types::Model> {
    let model = services::equipment_types::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("equipment-types"))]
pub async fn get_equipment_type(id: PathParam<i32>) -> JsonResult<equipment_types::Model> {
    json_ok(services::equipment_types::get(id.into_inner()).await?)
}

#[endpoint(tags("equipment-types"))]
pub async fn update_equipment_type(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEquipmentTypeRequest>,
) -> JsonResult<equipment_types::Model> {
    json_ok(services::equipment_types::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("equipment-types"))]
pub async fn delete_equipment_type(id: PathParam<i32>) -> EmptyResult {
    services::equipment_types::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("equipment-types"))]
pub async fn list_equipment_type_equipment(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<equipment::Model>> {
    json_ok(services::equipment_types::list_equipment(id.into_inner(), &query).await?)
}
