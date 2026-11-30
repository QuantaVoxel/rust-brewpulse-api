use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::inventory::ingredient_categories::{
    CreateIngredientCategoryRequest, IngredientCategoryFilterQuery, IngredientCategoryResponse,
    UpdateIngredientCategoryRequest,
};
use crate::dtos::v1::inventory::ingredients::IngredientResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    ingredient_categories, ingredients,
    prelude::{IngredientCategories, Ingredients},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::inventory::ingredients as ingredient_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, ingredient_categories::Column)] = &[
    ("id", ingredient_categories::Column::Id),
    ("name", ingredient_categories::Column::Name),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &IngredientCategoryFilterQuery,
) -> AppResult<PaginatedResponse<IngredientCategoryResponse>> {
    let conn = db::pool();
    let mut select = IngredientCategories::find();
    if let Some(name) = filter.name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(ingredient_categories::Column::Name.contains(name));
    }
    paginate_select(
        select,
        query,
        ingredient_categories::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(
    payload: CreateIngredientCategoryRequest,
) -> AppResult<IngredientCategoryResponse> {
    payload.validate()?;
    let active = ingredient_categories::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        description: Set(payload.description.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<IngredientCategoryResponse> {
    Ok(find_or_404::<IngredientCategories>(id, "IngredientCategory", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateIngredientCategoryRequest,
) -> AppResult<IngredientCategoryResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<IngredientCategories>(id, "IngredientCategory", conn).await?;
    let mut active: ingredient_categories::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<IngredientCategories>(id, "IngredientCategory", db::pool()).await
}

pub async fn list_ingredients(
    category_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<IngredientResponse>> {
    let conn = db::pool();
    find_or_404::<IngredientCategories>(category_id, "IngredientCategory", conn).await?;
    let select = Ingredients::find().filter(ingredients::Column::CategoryId.eq(category_id));
    paginate_select(
        select,
        query,
        ingredients::Column::Id,
        Order::Asc,
        ingredient_service::SORT_FIELDS,
        conn,
    )
    .await
}
