use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::packaging::packaging_runs::PackagingRunResponse;
use crate::dtos::v1::packaging::packaging_types::{
    CreatePackagingTypeRequest, PackagingTypeResponse, UpdatePackagingTypeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    packaging_runs, packaging_types,
    prelude::{PackagingRuns, PackagingTypes},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::packaging::packaging_runs as packaging_run_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, packaging_types::Column)] = &[
    ("id", packaging_types::Column::Id),
    ("name", packaging_types::Column::Name),
    ("volume_ounces", packaging_types::Column::VolumeOunces),
];

pub async fn list(query: &PaginationQuery) -> AppResult<PaginatedResponse<PackagingTypeResponse>> {
    paginate_select(
        PackagingTypes::find(),
        query,
        packaging_types::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        db::pool(),
    )
    .await
}

pub async fn create(payload: CreatePackagingTypeRequest) -> AppResult<PackagingTypeResponse> {
    payload.validate()?;
    let active = packaging_types::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        volume_ounces: Set(payload.volume_ounces),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<PackagingTypeResponse> {
    Ok(
        find_or_404::<PackagingTypes>(id, "PackagingType", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdatePackagingTypeRequest,
) -> AppResult<PackagingTypeResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<PackagingTypes>(id, "PackagingType", conn).await?;
    let mut active: packaging_types::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(volume_ounces) = payload.volume_ounces {
        active.volume_ounces = Set(volume_ounces);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<PackagingTypes>(id, "PackagingType", db::pool()).await
}

pub async fn list_packaging_runs(
    packaging_type_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<PackagingRunResponse>> {
    let conn = db::pool();
    find_or_404::<PackagingTypes>(packaging_type_id, "PackagingType", conn).await?;
    let select =
        PackagingRuns::find().filter(packaging_runs::Column::PackagingTypeId.eq(packaging_type_id));
    paginate_select(
        select,
        query,
        packaging_runs::Column::Id,
        Order::Asc,
        packaging_run_service::SORT_FIELDS,
        conn,
    )
    .await
}
