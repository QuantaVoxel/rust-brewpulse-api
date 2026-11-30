use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::assets::equipment::EquipmentResponse;
use crate::dtos::v1::operations::breweries::{
    BreweryFilterQuery, BreweryResponse, CreateBreweryRequest, UpdateBreweryRequest,
};
use crate::dtos::v1::operations::departments::DepartmentResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::operations::breweries as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("breweries"))]
pub async fn list_breweries(
    query: PaginationQuery,
    filter: BreweryFilterQuery,
) -> JsonResult<PaginatedResponse<BreweryResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("breweries"), status_codes(201, 400, 401, 409))]
pub async fn create_brewery(
    payload: JsonBody<CreateBreweryRequest>,
    res: &mut Response,
) -> JsonResult<BreweryResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("breweries"))]
pub async fn get_brewery(id: PathParam<i32>) -> JsonResult<BreweryResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("breweries"))]
pub async fn update_brewery(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBreweryRequest>,
) -> JsonResult<BreweryResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("breweries"))]
pub async fn delete_brewery(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("breweries"))]
pub async fn list_brewery_departments(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<DepartmentResponse>> {
    json_ok(service::list_departments(id.into_inner(), &query).await?)
}

#[endpoint(tags("breweries"))]
pub async fn list_brewery_equipment(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<EquipmentResponse>> {
    json_ok(service::list_equipment(id.into_inner(), &query).await?)
}
