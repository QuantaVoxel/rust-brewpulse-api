use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::sales::shipments::{
    CreateShipmentRequest, ShipmentFilterQuery, ShipmentResponse, UpdateShipmentRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::sales::shipments as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("shipments"))]
pub async fn list_shipments(
    query: PaginationQuery,
    filter: ShipmentFilterQuery,
) -> JsonResult<PaginatedResponse<ShipmentResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("shipments"), status_codes(201, 400, 401, 409))]
pub async fn create_shipment(
    payload: JsonBody<CreateShipmentRequest>,
    res: &mut Response,
) -> JsonResult<ShipmentResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("shipments"))]
pub async fn get_shipment(id: PathParam<i32>) -> JsonResult<ShipmentResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("shipments"))]
pub async fn update_shipment(
    id: PathParam<i32>,
    payload: JsonBody<UpdateShipmentRequest>,
) -> JsonResult<ShipmentResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("shipments"))]
pub async fn delete_shipment(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
