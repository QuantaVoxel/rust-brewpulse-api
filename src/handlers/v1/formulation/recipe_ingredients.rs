use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::formulation::recipe_ingredients::{
    CreateRecipeIngredientRequest, RecipeIngredientFilterQuery, RecipeIngredientResponse,
    UpdateRecipeIngredientRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::formulation::recipe_ingredients as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("recipe-ingredients"))]
pub async fn list_recipe_ingredients(
    query: PaginationQuery,
    filter: RecipeIngredientFilterQuery,
) -> JsonResult<PaginatedResponse<RecipeIngredientResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("recipe-ingredients"), status_codes(201, 400, 401, 409))]
pub async fn create_recipe_ingredient(
    payload: JsonBody<CreateRecipeIngredientRequest>,
    res: &mut Response,
) -> JsonResult<RecipeIngredientResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("recipe-ingredients"))]
pub async fn get_recipe_ingredient(id: PathParam<i32>) -> JsonResult<RecipeIngredientResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("recipe-ingredients"))]
pub async fn update_recipe_ingredient(
    id: PathParam<i32>,
    payload: JsonBody<UpdateRecipeIngredientRequest>,
) -> JsonResult<RecipeIngredientResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("recipe-ingredients"))]
pub async fn delete_recipe_ingredient(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
