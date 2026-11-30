use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::formulation::beer_styles::{
    BeerStyleFilterQuery, BeerStyleResponse, CreateBeerStyleRequest, UpdateBeerStyleRequest,
};
use crate::dtos::v1::formulation::recipes::RecipeResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    beer_styles,
    prelude::{BeerStyles, Recipes},
    recipes,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::formulation::recipes as recipe_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, beer_styles::Column)] = &[
    ("id", beer_styles::Column::Id),
    ("name", beer_styles::Column::Name),
    ("category", beer_styles::Column::Category),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &BeerStyleFilterQuery,
) -> AppResult<PaginatedResponse<BeerStyleResponse>> {
    let conn = db::pool();
    let mut select = BeerStyles::find();
    if let Some(category) = filter
        .category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        select = select.filter(beer_styles::Column::Category.eq(category));
    }
    paginate_select(select, query, beer_styles::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateBeerStyleRequest) -> AppResult<BeerStyleResponse> {
    payload.validate()?;
    let active = beer_styles::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        description: Set(payload.description.trim().to_owned()),
        category: Set(payload.category.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<BeerStyleResponse> {
    Ok(find_or_404::<BeerStyles>(id, "BeerStyle", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateBeerStyleRequest) -> AppResult<BeerStyleResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<BeerStyles>(id, "BeerStyle", conn).await?;
    let mut active: beer_styles::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_owned());
    }
    if let Some(category) = payload.category {
        active.category = Set(category.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<BeerStyles>(id, "BeerStyle", db::pool()).await
}

pub async fn list_recipes(
    style_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<RecipeResponse>> {
    let conn = db::pool();
    find_or_404::<BeerStyles>(style_id, "BeerStyle", conn).await?;
    let select = Recipes::find().filter(recipes::Column::StyleId.eq(style_id));
    paginate_select(
        select,
        query,
        recipes::Column::Id,
        Order::Asc,
        recipe_service::SORT_FIELDS,
        conn,
    )
    .await
}
