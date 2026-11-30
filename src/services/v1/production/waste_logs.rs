use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::waste_logs::{
    CreateWasteLogRequest, UpdateWasteLogRequest, WasteLogFilterQuery, WasteLogResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{prelude::WasteLogs, waste_logs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, waste_logs::Column)] = &[
    ("id", waste_logs::Column::Id),
    ("batch_id", waste_logs::Column::BatchId),
    ("employee_id", waste_logs::Column::EmployeeId),
    ("waste_date", waste_logs::Column::WasteDate),
    ("volume_lost_gallons", waste_logs::Column::VolumeLostGallons),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &WasteLogFilterQuery,
) -> AppResult<PaginatedResponse<WasteLogResponse>> {
    let conn = db::pool();
    let mut select = WasteLogs::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(waste_logs::Column::BatchId.eq(batch_id));
    }
    if let Some(employee_id) = filter.employee_id {
        select = select.filter(waste_logs::Column::EmployeeId.eq(employee_id));
    }
    paginate_select(
        select,
        query,
        waste_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateWasteLogRequest) -> AppResult<WasteLogResponse> {
    payload.validate()?;
    let active = waste_logs::ActiveModel {
        batch_id: Set(payload.batch_id),
        employee_id: Set(payload.employee_id),
        waste_date: Set(payload.waste_date),
        volume_lost_gallons: Set(payload.volume_lost_gallons),
        reason: Set(payload.reason.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<WasteLogResponse> {
    Ok(find_or_404::<WasteLogs>(id, "WasteLog", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateWasteLogRequest) -> AppResult<WasteLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<WasteLogs>(id, "WasteLog", conn).await?;
    let mut active: waste_logs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(employee_id) = payload.employee_id {
        active.employee_id = Set(employee_id);
    }
    if let Some(waste_date) = payload.waste_date {
        active.waste_date = Set(waste_date);
    }
    if let Some(volume_lost_gallons) = payload.volume_lost_gallons {
        active.volume_lost_gallons = Set(volume_lost_gallons);
    }
    if let Some(reason) = payload.reason {
        active.reason = Set(reason.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<WasteLogs>(id, "WasteLog", db::pool()).await
}
