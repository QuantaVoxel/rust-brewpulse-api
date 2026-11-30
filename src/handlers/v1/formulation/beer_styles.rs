use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::formulation::beer_styles::{
    BeerStyleFilterQuery, BeerStyleResponse, CreateBeerStyleRequest, UpdateBeerStyleRequest,
};
use crate::dtos::v1::formulation::recipes::RecipeResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::formulation::beer_styles as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("beer-styles"))]
pub async fn list_beer_styles(
    query: PaginationQuery,
    filter: BeerStyleFilterQuery,
) -> JsonResult<PaginatedResponse<BeerStyleResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("beer-styles"), status_codes(201, 400, 401, 409))]
pub async fn create_beer_style(
    payload: JsonBody<CreateBeerStyleRequest>,
    res: &mut Response,
) -> JsonResult<BeerStyleResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("beer-styles"))]
pub async fn get_beer_style(id: PathParam<i32>) -> JsonResult<BeerStyleResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("beer-styles"))]
pub async fn update_beer_style(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBeerStyleRequest>,
) -> JsonResult<BeerStyleResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("beer-styles"))]
pub async fn delete_beer_style(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("beer-styles"))]
pub async fn list_beer_style_recipes(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<RecipeResponse>> {
    json_ok(service::list_recipes(id.into_inner(), &query).await?)
}
