use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::formulation::yeast_generations::YeastGenerationResponse;
use crate::dtos::v1::formulation::yeast_strains::{
    CreateYeastStrainRequest, UpdateYeastStrainRequest, YeastStrainFilterQuery,
    YeastStrainResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    prelude::{YeastGenerations, YeastStrains},
    yeast_generations, yeast_strains,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::formulation::yeast_generations as yeast_gen_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, yeast_strains::Column)] = &[
    ("id", yeast_strains::Column::Id),
    ("name", yeast_strains::Column::Name),
    ("supplier", yeast_strains::Column::Supplier),
    ("attenuation_rate", yeast_strains::Column::AttenuationRate),
    ("flocculation", yeast_strains::Column::Flocculation),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &YeastStrainFilterQuery,
) -> AppResult<PaginatedResponse<YeastStrainResponse>> {
    let conn = db::pool();
    let mut select = YeastStrains::find();
    if let Some(supplier) = filter
        .supplier
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        select = select.filter(yeast_strains::Column::Supplier.eq(supplier));
    }
    if let Some(flocculation) = filter
        .flocculation
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        select = select.filter(yeast_strains::Column::Flocculation.eq(flocculation));
    }
    paginate_select(
        select,
        query,
        yeast_strains::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateYeastStrainRequest) -> AppResult<YeastStrainResponse> {
    payload.validate()?;
    let active = yeast_strains::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        supplier: Set(payload.supplier.trim().to_owned()),
        attenuation_rate: Set(payload.attenuation_rate),
        flocculation: Set(payload.flocculation.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<YeastStrainResponse> {
    Ok(find_or_404::<YeastStrains>(id, "YeastStrain", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateYeastStrainRequest,
) -> AppResult<YeastStrainResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<YeastStrains>(id, "YeastStrain", conn).await?;
    let mut active: yeast_strains::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(supplier) = payload.supplier {
        active.supplier = Set(supplier.trim().to_owned());
    }
    if let Some(attenuation_rate) = payload.attenuation_rate {
        active.attenuation_rate = Set(attenuation_rate);
    }
    if let Some(flocculation) = payload.flocculation {
        active.flocculation = Set(flocculation.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<YeastStrains>(id, "YeastStrain", db::pool()).await
}

pub async fn list_yeast_generations(
    strain_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<YeastGenerationResponse>> {
    let conn = db::pool();
    find_or_404::<YeastStrains>(strain_id, "YeastStrain", conn).await?;
    let select =
        YeastGenerations::find().filter(yeast_generations::Column::YeastStrainId.eq(strain_id));
    paginate_select(
        select,
        query,
        yeast_generations::Column::GenerationNumber,
        Order::Asc,
        yeast_gen_service::SORT_FIELDS,
        conn,
    )
    .await
}
