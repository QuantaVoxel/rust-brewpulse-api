use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::production::BatchResponse;
use crate::dtos::v1::formulation::recipe_ingredients::RecipeIngredientResponse;
use crate::dtos::v1::formulation::recipes::{
    CreateRecipeRequest, RecipeFilterQuery, RecipeResponse, UpdateRecipeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::formulation::recipes as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("recipes"))]
pub async fn list_recipes(
    query: PaginationQuery,
    filter: RecipeFilterQuery,
) -> JsonResult<PaginatedResponse<RecipeResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("recipes"), status_codes(201, 400, 401, 409))]
pub async fn create_recipe(
    payload: JsonBody<CreateRecipeRequest>,
    res: &mut Response,
) -> JsonResult<RecipeResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("recipes"))]
pub async fn get_recipe(id: PathParam<i32>) -> JsonResult<RecipeResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("recipes"))]
pub async fn update_recipe(
    id: PathParam<i32>,
    payload: JsonBody<UpdateRecipeRequest>,
) -> JsonResult<RecipeResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("recipes"))]
pub async fn delete_recipe(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("recipes"))]
pub async fn list_recipe_batches(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<BatchResponse>> {
    json_ok(service::list_batches(id.into_inner(), &query).await?)
}

#[endpoint(tags("recipes"))]
pub async fn list_recipe_recipe_ingredients(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<RecipeIngredientResponse>> {
    json_ok(service::list_recipe_ingredients(id.into_inner(), &query).await?)
}
