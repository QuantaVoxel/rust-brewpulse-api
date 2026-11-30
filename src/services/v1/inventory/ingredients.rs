use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::inventory::ingredients::{
    CreateIngredientRequest, IngredientFilterQuery, IngredientResponse, UpdateIngredientRequest,
};
use crate::dtos::v1::inventory::inventory_lots::InventoryLotResponse;
use crate::dtos::v1::formulation::recipe_ingredients::RecipeIngredientResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    ingredients, inventory_lots,
    prelude::{Ingredients, InventoryLots, RecipeIngredients},
    recipe_ingredients,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::inventory::inventory_lots as lot_service;
use crate::services::v1::formulation::recipe_ingredients as recipe_ing_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, ingredients::Column)] = &[
    ("id", ingredients::Column::Id),
    ("category_id", ingredients::Column::CategoryId),
    ("name", ingredients::Column::Name),
    ("unit_of_measure", ingredients::Column::UnitOfMeasure),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &IngredientFilterQuery,
) -> AppResult<PaginatedResponse<IngredientResponse>> {
    let conn = db::pool();
    let mut select = Ingredients::find();
    if let Some(category_id) = filter.category_id {
        select = select.filter(ingredients::Column::CategoryId.eq(category_id));
    }
    if let Some(uom) = filter
        .unit_of_measure
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        select = select.filter(ingredients::Column::UnitOfMeasure.eq(uom));
    }
    paginate_select(select, query, ingredients::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateIngredientRequest) -> AppResult<IngredientResponse> {
    payload.validate()?;
    let active = ingredients::ActiveModel {
        category_id: Set(payload.category_id),
        name: Set(payload.name.trim().to_owned()),
        unit_of_measure: Set(payload.unit_of_measure.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<IngredientResponse> {
    Ok(find_or_404::<Ingredients>(id, "Ingredient", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateIngredientRequest) -> AppResult<IngredientResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Ingredients>(id, "Ingredient", conn).await?;
    let mut active: ingredients::ActiveModel = existing.into();
    if let Some(category_id) = payload.category_id {
        active.category_id = Set(category_id);
    }
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(uom) = payload.unit_of_measure {
        active.unit_of_measure = Set(uom.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Ingredients>(id, "Ingredient", db::pool()).await
}

pub async fn list_inventory_lots(
    ingredient_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<InventoryLotResponse>> {
    let conn = db::pool();
    find_or_404::<Ingredients>(ingredient_id, "Ingredient", conn).await?;
    let select = InventoryLots::find().filter(inventory_lots::Column::IngredientId.eq(ingredient_id));
    lot_service::paginate_lot_select(select, query, false, conn).await
}

pub async fn list_recipe_ingredients(
    ingredient_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<RecipeIngredientResponse>> {
    let conn = db::pool();
    find_or_404::<Ingredients>(ingredient_id, "Ingredient", conn).await?;
    let select =
        RecipeIngredients::find().filter(recipe_ingredients::Column::IngredientId.eq(ingredient_id));
    paginate_select(
        select,
        query,
        recipe_ingredients::Column::Id,
        Order::Asc,
        recipe_ing_service::SORT_FIELDS,
        conn,
    )
    .await
}
