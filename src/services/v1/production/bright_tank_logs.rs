use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::production::bright_tank_logs::{
    BrightTankLogFilterQuery, BrightTankLogResponse, CreateBrightTankLogRequest,
    UpdateBrightTankLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{bright_tank_logs, prelude::BrightTankLogs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, bright_tank_logs::Column)] = &[
    ("id", bright_tank_logs::Column::Id),
    ("batch_id", bright_tank_logs::Column::BatchId),
    ("vessel_id", bright_tank_logs::Column::VesselId),
    ("transfer_date", bright_tank_logs::Column::TransferDate),
    ("carbonation_vol", bright_tank_logs::Column::CarbonationVol),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &BrightTankLogFilterQuery,
) -> AppResult<PaginatedResponse<BrightTankLogResponse>> {
    let conn = db::pool();
    let mut select = BrightTankLogs::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(bright_tank_logs::Column::BatchId.eq(batch_id));
    }
    if let Some(vessel_id) = filter.vessel_id {
        select = select.filter(bright_tank_logs::Column::VesselId.eq(vessel_id));
    }
    paginate_select(
        select,
        query,
        bright_tank_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateBrightTankLogRequest) -> AppResult<BrightTankLogResponse> {
    payload.validate()?;
    let active = bright_tank_logs::ActiveModel {
        batch_id: Set(payload.batch_id),
        vessel_id: Set(payload.vessel_id),
        transfer_date: Set(payload.transfer_date),
        carbonation_vol: Set(payload.carbonation_vol),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<BrightTankLogResponse> {
    Ok(
        find_or_404::<BrightTankLogs>(id, "BrightTankLog", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateBrightTankLogRequest,
) -> AppResult<BrightTankLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<BrightTankLogs>(id, "BrightTankLog", conn).await?;
    let mut active: bright_tank_logs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(vessel_id) = payload.vessel_id {
        active.vessel_id = Set(vessel_id);
    }
    if let Some(transfer_date) = payload.transfer_date {
        active.transfer_date = Set(transfer_date);
    }
    if let Some(carbonation_vol) = payload.carbonation_vol {
        active.carbonation_vol = Set(carbonation_vol);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<BrightTankLogs>(id, "BrightTankLog", db::pool()).await
}
