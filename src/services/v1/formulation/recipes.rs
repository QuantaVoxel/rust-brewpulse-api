use rust_decimal::Decimal;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::BatchResponse;
use crate::dtos::v1::formulation::recipe_ingredients::RecipeIngredientResponse;
use crate::dtos::v1::formulation::recipes::{
    CreateRecipeRequest, RecipeFilterQuery, RecipeResponse, UpdateRecipeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    batches,
    prelude::{Batches, RecipeIngredients, Recipes},
    recipe_ingredients, recipes,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::formulation::recipe_ingredients as recipe_ing_service;
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, recipes::Column)] = &[
    ("id", recipes::Column::Id),
    ("style_id", recipes::Column::StyleId),
    ("name", recipes::Column::Name),
    ("target_og", recipes::Column::TargetOg),
    ("target_fg", recipes::Column::TargetFg),
    ("target_abv", recipes::Column::TargetAbv),
    ("target_ibu", recipes::Column::TargetIbu),
];

pub const BATCH_SORT_FIELDS: &[(&str, batches::Column)] = &[
    ("id", batches::Column::Id),
    ("recipe_id", batches::Column::RecipeId),
    ("yeast_generation_id", batches::Column::YeastGenerationId),
    ("brew_date", batches::Column::BrewDate),
    ("volume_gallons", batches::Column::VolumeGallons),
];

fn validate_gravities(target_og: Decimal, target_fg: Decimal) -> AppResult<()> {
    if target_fg > target_og {
        return Err(AppError::bad_request(
            "target_fg must be less than or equal to target_og",
        ));
    }
    Ok(())
}

pub async fn list(
    query: &PaginationQuery,
    filter: &RecipeFilterQuery,
) -> AppResult<PaginatedResponse<RecipeResponse>> {
    let conn = db::pool();
    let mut select = Recipes::find();
    if let Some(style_id) = filter.style_id {
        select = select.filter(recipes::Column::StyleId.eq(style_id));
    }
    paginate_select(select, query, recipes::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateRecipeRequest) -> AppResult<RecipeResponse> {
    payload.validate()?;
    validate_gravities(payload.target_og, payload.target_fg)?;
    let active = recipes::ActiveModel {
        style_id: Set(payload.style_id),
        name: Set(payload.name.trim().to_owned()),
        target_og: Set(payload.target_og),
        target_fg: Set(payload.target_fg),
        target_abv: Set(payload.target_abv),
        target_ibu: Set(payload.target_ibu),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<RecipeResponse> {
    Ok(find_or_404::<Recipes>(id, "Recipe", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateRecipeRequest) -> AppResult<RecipeResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Recipes>(id, "Recipe", conn).await?;
    let effective_og = payload.target_og.unwrap_or(existing.target_og);
    let effective_fg = payload.target_fg.unwrap_or(existing.target_fg);
    validate_gravities(effective_og, effective_fg)?;

    let mut active: recipes::ActiveModel = existing.into();
    if let Some(style_id) = payload.style_id {
        active.style_id = Set(style_id);
    }
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(target_og) = payload.target_og {
        active.target_og = Set(target_og);
    }
    if let Some(target_fg) = payload.target_fg {
        active.target_fg = Set(target_fg);
    }
    if let Some(target_abv) = payload.target_abv {
        active.target_abv = Set(target_abv);
    }
    if let Some(target_ibu) = payload.target_ibu {
        active.target_ibu = Set(target_ibu);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Recipes>(id, "Recipe", db::pool()).await
}

pub async fn list_batches(
    recipe_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<BatchResponse>> {
    let conn = db::pool();
    find_or_404::<Recipes>(recipe_id, "Recipe", conn).await?;
    let select = Batches::find().filter(batches::Column::RecipeId.eq(recipe_id));
    paginate_select(
        select,
        query,
        batches::Column::Id,
        Order::Asc,
        BATCH_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_recipe_ingredients(
    recipe_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<RecipeIngredientResponse>> {
    let conn = db::pool();
    find_or_404::<Recipes>(recipe_id, "Recipe", conn).await?;
    let select =
        RecipeIngredients::find().filter(recipe_ingredients::Column::RecipeId.eq(recipe_id));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_recipe_gravity_validation() {
        assert!(
            validate_gravities(
                Decimal::from_str("1.065").unwrap(),
                Decimal::from_str("1.012").unwrap()
            )
            .is_ok()
        );
        assert!(
            validate_gravities(
                Decimal::from_str("1.012").unwrap(),
                Decimal::from_str("1.065").unwrap()
            )
            .is_err()
        );
    }
}
