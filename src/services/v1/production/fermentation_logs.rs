use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set, TransactionTrait,
};
use validator::Validate;

use crate::dtos::v1::production::fermentation_logs::{
    BulkCreateFermentationLogsRequest, BulkCreateFermentationLogsResponse,
    CreateFermentationLogRequest, FermentationLogFilterQuery, FermentationLogResponse,
    UpdateFermentationLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{fermentation_logs, prelude::FermentationLogs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, fermentation_logs::Column)] = &[
    ("id", fermentation_logs::Column::Id),
    ("batch_id", fermentation_logs::Column::BatchId),
    ("vessel_id", fermentation_logs::Column::VesselId),
    ("log_date", fermentation_logs::Column::LogDate),
    ("temperature", fermentation_logs::Column::Temperature),
    ("gravity", fermentation_logs::Column::Gravity),
    ("ph", fermentation_logs::Column::Ph),
];

fn to_active_model(payload: CreateFermentationLogRequest) -> fermentation_logs::ActiveModel {
    fermentation_logs::ActiveModel {
        batch_id: Set(payload.batch_id),
        vessel_id: Set(payload.vessel_id),
        log_date: Set(payload.log_date),
        temperature: Set(payload.temperature),
        gravity: Set(payload.gravity),
        ph: Set(payload.ph),
        ..Default::default()
    }
}

pub async fn list(
    query: &PaginationQuery,
    filter: &FermentationLogFilterQuery,
) -> AppResult<PaginatedResponse<FermentationLogResponse>> {
    if let (Some(start), Some(end)) = (filter.start_date, filter.end_date)
        && start > end
    {
        return Err(AppError::bad_request(
            "start_date must be less than or equal to end_date",
        ));
    }

    let conn = db::pool();
    let mut select = FermentationLogs::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(fermentation_logs::Column::BatchId.eq(batch_id));
    }
    if let Some(vessel_id) = filter.vessel_id {
        select = select.filter(fermentation_logs::Column::VesselId.eq(vessel_id));
    }
    if let Some(start_date) = filter.start_date {
        select = select.filter(fermentation_logs::Column::LogDate.gte(start_date));
    }
    if let Some(end_date) = filter.end_date {
        select = select.filter(fermentation_logs::Column::LogDate.lte(end_date));
    }

    paginate_select(
        select,
        query,
        fermentation_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateFermentationLogRequest) -> AppResult<FermentationLogResponse> {
    payload.validate()?;
    let active = to_active_model(payload);
    Ok(active.insert(db::pool()).await?.into())
}

/// Atomically inserts all fermentation log entries in a single database transaction.
/// If any entry fails validation or triggers a foreign-key / check constraint error,
/// the entire transaction rolls back cleanly.
pub async fn create_bulk(
    payload: BulkCreateFermentationLogsRequest,
) -> AppResult<BulkCreateFermentationLogsResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;
    let mut created = Vec::with_capacity(payload.logs.len());
    for item in payload.logs {
        let active = to_active_model(item);
        let inserted = active.insert(&txn).await?;
        created.push(FermentationLogResponse::from(inserted));
    }
    txn.commit().await?;
    Ok(BulkCreateFermentationLogsResponse {
        inserted: created.len(),
        logs: created,
    })
}

pub async fn get(id: i32) -> AppResult<FermentationLogResponse> {
    Ok(
        find_or_404::<FermentationLogs>(id, "FermentationLog", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateFermentationLogRequest,
) -> AppResult<FermentationLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<FermentationLogs>(id, "FermentationLog", conn).await?;
    let mut active: fermentation_logs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(vessel_id) = payload.vessel_id {
        active.vessel_id = Set(vessel_id);
    }
    if let Some(log_date) = payload.log_date {
        active.log_date = Set(log_date);
    }
    if let Some(temperature) = payload.temperature {
        active.temperature = Set(temperature);
    }
    if let Some(gravity) = payload.gravity {
        active.gravity = Set(gravity);
    }
    if let Some(ph) = payload.ph {
        active.ph = Set(ph);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<FermentationLogs>(id, "FermentationLog", db::pool()).await
}
