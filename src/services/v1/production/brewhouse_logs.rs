use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::brewhouse_logs::{
    BrewhouseLogFilterQuery, BrewhouseLogResponse, CreateBrewhouseLogRequest,
    UpdateBrewhouseLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{brewhouse_logs, prelude::BrewhouseLogs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, brewhouse_logs::Column)] = &[
    ("id", brewhouse_logs::Column::Id),
    ("batch_id", brewhouse_logs::Column::BatchId),
    ("mash_temperature", brewhouse_logs::Column::MashTemperature),
    ("mash_ph", brewhouse_logs::Column::MashPh),
    ("boil_time_minutes", brewhouse_logs::Column::BoilTimeMinutes),
    ("pre_boil_gravity", brewhouse_logs::Column::PreBoilGravity),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &BrewhouseLogFilterQuery,
) -> AppResult<PaginatedResponse<BrewhouseLogResponse>> {
    let conn = db::pool();
    let mut select = BrewhouseLogs::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(brewhouse_logs::Column::BatchId.eq(batch_id));
    }
    paginate_select(
        select,
        query,
        brewhouse_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateBrewhouseLogRequest) -> AppResult<BrewhouseLogResponse> {
    payload.validate()?;
    let active = brewhouse_logs::ActiveModel {
        batch_id: Set(payload.batch_id),
        mash_temperature: Set(payload.mash_temperature),
        mash_ph: Set(payload.mash_ph),
        boil_time_minutes: Set(payload.boil_time_minutes),
        pre_boil_gravity: Set(payload.pre_boil_gravity),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<BrewhouseLogResponse> {
    Ok(find_or_404::<BrewhouseLogs>(id, "BrewhouseLog", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateBrewhouseLogRequest,
) -> AppResult<BrewhouseLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<BrewhouseLogs>(id, "BrewhouseLog", conn).await?;
    let mut active: brewhouse_logs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(mash_temperature) = payload.mash_temperature {
        active.mash_temperature = Set(mash_temperature);
    }
    if let Some(mash_ph) = payload.mash_ph {
        active.mash_ph = Set(mash_ph);
    }
    if let Some(boil_time_minutes) = payload.boil_time_minutes {
        active.boil_time_minutes = Set(boil_time_minutes);
    }
    if let Some(pre_boil_gravity) = payload.pre_boil_gravity {
        active.pre_boil_gravity = Set(pre_boil_gravity);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<BrewhouseLogs>(id, "BrewhouseLog", db::pool()).await
}
