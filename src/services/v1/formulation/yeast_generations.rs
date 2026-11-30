use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::BatchResponse;
use crate::dtos::v1::formulation::yeast_generations::{
    CreateYeastGenerationRequest, UpdateYeastGenerationRequest, YeastGenerationFilterQuery,
    YeastGenerationResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    batches,
    prelude::{Batches, YeastGenerations},
    yeast_generations,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::formulation::recipes as recipe_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, yeast_generations::Column)] = &[
    ("id", yeast_generations::Column::Id),
    ("yeast_strain_id", yeast_generations::Column::YeastStrainId),
    (
        "generation_number",
        yeast_generations::Column::GenerationNumber,
    ),
    ("harvest_date", yeast_generations::Column::HarvestDate),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &YeastGenerationFilterQuery,
) -> AppResult<PaginatedResponse<YeastGenerationResponse>> {
    let conn = db::pool();
    let mut select = YeastGenerations::find();
    if let Some(yeast_strain_id) = filter.yeast_strain_id {
        select = select.filter(yeast_generations::Column::YeastStrainId.eq(yeast_strain_id));
    }
    paginate_select(
        select,
        query,
        yeast_generations::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateYeastGenerationRequest) -> AppResult<YeastGenerationResponse> {
    payload.validate()?;
    let active = yeast_generations::ActiveModel {
        yeast_strain_id: Set(payload.yeast_strain_id),
        generation_number: Set(payload.generation_number),
        harvest_date: Set(payload.harvest_date),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<YeastGenerationResponse> {
    Ok(find_or_404::<YeastGenerations>(id, "YeastGeneration", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateYeastGenerationRequest,
) -> AppResult<YeastGenerationResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<YeastGenerations>(id, "YeastGeneration", conn).await?;
    let mut active: yeast_generations::ActiveModel = existing.into();
    if let Some(yeast_strain_id) = payload.yeast_strain_id {
        active.yeast_strain_id = Set(yeast_strain_id);
    }
    if let Some(generation_number) = payload.generation_number {
        active.generation_number = Set(generation_number);
    }
    if let Some(harvest_date) = payload.harvest_date {
        active.harvest_date = Set(harvest_date);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<YeastGenerations>(id, "YeastGeneration", db::pool()).await
}

pub async fn list_batches(
    generation_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<BatchResponse>> {
    let conn = db::pool();
    find_or_404::<YeastGenerations>(generation_id, "YeastGeneration", conn).await?;
    let select = Batches::find().filter(batches::Column::YeastGenerationId.eq(generation_id));
    paginate_select(
        select,
        query,
        batches::Column::Id,
        Order::Asc,
        recipe_service::BATCH_SORT_FIELDS,
        conn,
    )
    .await
}
