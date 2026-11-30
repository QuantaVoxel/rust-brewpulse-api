use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::inventory::ingredient_categories::{
    CreateIngredientCategoryRequest, IngredientCategoryFilterQuery, IngredientCategoryResponse,
    UpdateIngredientCategoryRequest,
};
use crate::dtos::v1::inventory::ingredients::IngredientResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::inventory::ingredient_categories as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("ingredient-categories"))]
pub async fn list_ingredient_categories(
    query: PaginationQuery,
    filter: IngredientCategoryFilterQuery,
) -> JsonResult<PaginatedResponse<IngredientCategoryResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("ingredient-categories"), status_codes(201, 400, 401, 409))]
pub async fn create_ingredient_category(
    payload: JsonBody<CreateIngredientCategoryRequest>,
    res: &mut Response,
) -> JsonResult<IngredientCategoryResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("ingredient-categories"))]
pub async fn get_ingredient_category(id: PathParam<i32>) -> JsonResult<IngredientCategoryResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("ingredient-categories"))]
pub async fn update_ingredient_category(
    id: PathParam<i32>,
    payload: JsonBody<UpdateIngredientCategoryRequest>,
) -> JsonResult<IngredientCategoryResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("ingredient-categories"))]
pub async fn delete_ingredient_category(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("ingredient-categories"))]
pub async fn list_category_ingredients(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<IngredientResponse>> {
    json_ok(service::list_ingredients(id.into_inner(), &query).await?)
}
