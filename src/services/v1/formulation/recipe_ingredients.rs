use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::formulation::recipe_ingredients::{
    CreateRecipeIngredientRequest, RecipeIngredientFilterQuery, RecipeIngredientResponse,
    UpdateRecipeIngredientRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{prelude::RecipeIngredients, recipe_ingredients};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, recipe_ingredients::Column)] = &[
    ("id", recipe_ingredients::Column::Id),
    ("recipe_id", recipe_ingredients::Column::RecipeId),
    ("ingredient_id", recipe_ingredients::Column::IngredientId),
    ("amount", recipe_ingredients::Column::Amount),
    (
        "addition_time_minutes",
        recipe_ingredients::Column::AdditionTimeMinutes,
    ),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &RecipeIngredientFilterQuery,
) -> AppResult<PaginatedResponse<RecipeIngredientResponse>> {
    let conn = db::pool();
    let mut select = RecipeIngredients::find();
    if let Some(recipe_id) = filter.recipe_id {
        select = select.filter(recipe_ingredients::Column::RecipeId.eq(recipe_id));
    }
    if let Some(ingredient_id) = filter.ingredient_id {
        select = select.filter(recipe_ingredients::Column::IngredientId.eq(ingredient_id));
    }
    paginate_select(
        select,
        query,
        recipe_ingredients::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(
    payload: CreateRecipeIngredientRequest,
) -> AppResult<RecipeIngredientResponse> {
    payload.validate()?;
    let active = recipe_ingredients::ActiveModel {
        recipe_id: Set(payload.recipe_id),
        ingredient_id: Set(payload.ingredient_id),
        amount: Set(payload.amount),
        addition_time_minutes: Set(payload.addition_time_minutes),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<RecipeIngredientResponse> {
    Ok(find_or_404::<RecipeIngredients>(id, "RecipeIngredient", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateRecipeIngredientRequest,
) -> AppResult<RecipeIngredientResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<RecipeIngredients>(id, "RecipeIngredient", conn).await?;
    let mut active: recipe_ingredients::ActiveModel = existing.into();
    if let Some(recipe_id) = payload.recipe_id {
        active.recipe_id = Set(recipe_id);
    }
    if let Some(ingredient_id) = payload.ingredient_id {
        active.ingredient_id = Set(ingredient_id);
    }
    if let Some(amount) = payload.amount {
        active.amount = Set(amount);
    }
    if let Some(addition_time_minutes) = payload.addition_time_minutes {
        active.addition_time_minutes = Set(addition_time_minutes);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<RecipeIngredients>(id, "RecipeIngredient", db::pool()).await
}
