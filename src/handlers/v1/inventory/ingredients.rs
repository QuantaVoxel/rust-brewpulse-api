use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::inventory::ingredients::{
    CreateIngredientRequest, IngredientFilterQuery, IngredientResponse, UpdateIngredientRequest,
};
use crate::dtos::v1::inventory::inventory_lots::InventoryLotResponse;
use crate::dtos::v1::formulation::recipe_ingredients::RecipeIngredientResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::inventory::ingredients as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("ingredients"))]
pub async fn list_ingredients(
    query: PaginationQuery,
    filter: IngredientFilterQuery,
) -> JsonResult<PaginatedResponse<IngredientResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("ingredients"), status_codes(201, 400, 401, 409))]
pub async fn create_ingredient(
    payload: JsonBody<CreateIngredientRequest>,
    res: &mut Response,
) -> JsonResult<IngredientResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("ingredients"))]
pub async fn get_ingredient(id: PathParam<i32>) -> JsonResult<IngredientResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("ingredients"))]
pub async fn update_ingredient(
    id: PathParam<i32>,
    payload: JsonBody<UpdateIngredientRequest>,
) -> JsonResult<IngredientResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("ingredients"))]
pub async fn delete_ingredient(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("ingredients"))]
pub async fn list_ingredient_inventory_lots(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<InventoryLotResponse>> {
    json_ok(service::list_inventory_lots(id.into_inner(), &query).await?)
}

#[endpoint(tags("ingredients"))]
pub async fn list_ingredient_recipe_ingredients(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<RecipeIngredientResponse>> {
    json_ok(service::list_recipe_ingredients(id.into_inner(), &query).await?)
}
