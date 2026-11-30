use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::dry_hopping_logs::{
    CreateDryHoppingLogRequest, DryHoppingLogFilterQuery, DryHoppingLogResponse,
    UpdateDryHoppingLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{dry_hopping_logs, prelude::DryHoppingLogs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, dry_hopping_logs::Column)] = &[
    ("id", dry_hopping_logs::Column::Id),
    ("batch_id", dry_hopping_logs::Column::BatchId),
    ("lot_id", dry_hopping_logs::Column::LotId),
    ("amount", dry_hopping_logs::Column::Amount),
    ("addition_date", dry_hopping_logs::Column::AdditionDate),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &DryHoppingLogFilterQuery,
) -> AppResult<PaginatedResponse<DryHoppingLogResponse>> {
    let conn = db::pool();
    let mut select = DryHoppingLogs::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(dry_hopping_logs::Column::BatchId.eq(batch_id));
    }
    if let Some(lot_id) = filter.lot_id {
        select = select.filter(dry_hopping_logs::Column::LotId.eq(lot_id));
    }
    paginate_select(
        select,
        query,
        dry_hopping_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateDryHoppingLogRequest) -> AppResult<DryHoppingLogResponse> {
    payload.validate()?;
    let active = dry_hopping_logs::ActiveModel {
        batch_id: Set(payload.batch_id),
        lot_id: Set(payload.lot_id),
        amount: Set(payload.amount),
        addition_date: Set(payload.addition_date),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<DryHoppingLogResponse> {
    Ok(
        find_or_404::<DryHoppingLogs>(id, "DryHoppingLog", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateDryHoppingLogRequest,
) -> AppResult<DryHoppingLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<DryHoppingLogs>(id, "DryHoppingLog", conn).await?;
    let mut active: dry_hopping_logs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(lot_id) = payload.lot_id {
        active.lot_id = Set(lot_id);
    }
    if let Some(amount) = payload.amount {
        active.amount = Set(amount);
    }
    if let Some(addition_date) = payload.addition_date {
        active.addition_date = Set(addition_date);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<DryHoppingLogs>(id, "DryHoppingLog", db::pool()).await
}
