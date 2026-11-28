use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::breweries::{BreweryFilterQuery, CreateBreweryRequest, UpdateBreweryRequest};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{breweries, departments, equipment};
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("breweries"))]
pub async fn list_breweries(
    query: PaginationQuery,
    filter: BreweryFilterQuery,
) -> JsonResult<PaginatedResponse<breweries::Model>> {
    json_ok(services::breweries::list(&query, &filter).await?)
}

#[endpoint(tags("breweries"), status_codes(201, 400, 401, 409))]
pub async fn create_brewery(
    payload: JsonBody<CreateBreweryRequest>,
    res: &mut Response,
) -> JsonResult<breweries::Model> {
    let model = services::breweries::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("breweries"))]
pub async fn get_brewery(id: PathParam<i32>) -> JsonResult<breweries::Model> {
    json_ok(services::breweries::get(id.into_inner()).await?)
}

#[endpoint(tags("breweries"))]
pub async fn update_brewery(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBreweryRequest>,
) -> JsonResult<breweries::Model> {
    json_ok(services::breweries::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("breweries"))]
pub async fn delete_brewery(id: PathParam<i32>) -> EmptyResult {
    services::breweries::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("breweries"))]
pub async fn list_brewery_departments(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<departments::Model>> {
    json_ok(services::breweries::list_departments(id.into_inner(), &query).await?)
}

#[endpoint(tags("breweries"))]
pub async fn list_brewery_equipment(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<equipment::Model>> {
    json_ok(services::breweries::list_equipment(id.into_inner(), &query).await?)
}
