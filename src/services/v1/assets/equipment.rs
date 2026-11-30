use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::assets::equipment::{
    CreateEquipmentRequest, EquipmentFilterQuery, EquipmentResponse, UpdateEquipmentRequest,
};
use crate::dtos::v1::assets::maintenance_logs::MaintenanceLogResponse;
use crate::dtos::v1::production::{BrightTankLogResponse, FermentationLogResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    bright_tank_logs, equipment, fermentation_logs, maintenance_logs,
    prelude::{BrightTankLogs, Equipment, FermentationLogs, MaintenanceLogs},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::assets::maintenance_logs as maint_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, equipment::Column)] = &[
    ("id", equipment::Column::Id),
    ("brewery_id", equipment::Column::BreweryId),
    ("type_id", equipment::Column::TypeId),
    ("name", equipment::Column::Name),
    ("capacity_gallons", equipment::Column::CapacityGallons),
];

const FERMENTATION_SORT_FIELDS: &[(&str, fermentation_logs::Column)] = &[
    ("id", fermentation_logs::Column::Id),
    ("batch_id", fermentation_logs::Column::BatchId),
    ("log_date", fermentation_logs::Column::LogDate),
    ("temperature", fermentation_logs::Column::Temperature),
    ("gravity", fermentation_logs::Column::Gravity),
    ("ph", fermentation_logs::Column::Ph),
];

const BRIGHT_TANK_SORT_FIELDS: &[(&str, bright_tank_logs::Column)] = &[
    ("id", bright_tank_logs::Column::Id),
    ("batch_id", bright_tank_logs::Column::BatchId),
    ("transfer_date", bright_tank_logs::Column::TransferDate),
    ("carbonation_vol", bright_tank_logs::Column::CarbonationVol),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &EquipmentFilterQuery,
) -> AppResult<PaginatedResponse<EquipmentResponse>> {
    let conn = db::pool();
    let mut select = Equipment::find();
    if let Some(brewery_id) = filter.brewery_id {
        select = select.filter(equipment::Column::BreweryId.eq(brewery_id));
    }
    if let Some(type_id) = filter.type_id {
        select = select.filter(equipment::Column::TypeId.eq(type_id));
    }
    paginate_select(select, query, equipment::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateEquipmentRequest) -> AppResult<EquipmentResponse> {
    payload.validate()?;
    let active = equipment::ActiveModel {
        brewery_id: Set(payload.brewery_id),
        type_id: Set(payload.type_id),
        name: Set(payload.name.trim().to_owned()),
        capacity_gallons: Set(payload.capacity_gallons),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<EquipmentResponse> {
    Ok(find_or_404::<Equipment>(id, "Equipment", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateEquipmentRequest) -> AppResult<EquipmentResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Equipment>(id, "Equipment", conn).await?;
    let mut active: equipment::ActiveModel = existing.into();
    if let Some(brewery_id) = payload.brewery_id {
        active.brewery_id = Set(brewery_id);
    }
    if let Some(type_id) = payload.type_id {
        active.type_id = Set(type_id);
    }
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(capacity_gallons) = payload.capacity_gallons {
        active.capacity_gallons = Set(capacity_gallons);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Equipment>(id, "Equipment", db::pool()).await
}

pub async fn list_fermentation_logs(
    equipment_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<FermentationLogResponse>> {
    let conn = db::pool();
    find_or_404::<Equipment>(equipment_id, "Equipment", conn).await?;
    let select =
        FermentationLogs::find().filter(fermentation_logs::Column::VesselId.eq(equipment_id));
    paginate_select(
        select,
        query,
        fermentation_logs::Column::Id,
        Order::Asc,
        FERMENTATION_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_bright_tank_logs(
    equipment_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<BrightTankLogResponse>> {
    let conn = db::pool();
    find_or_404::<Equipment>(equipment_id, "Equipment", conn).await?;
    let select =
        BrightTankLogs::find().filter(bright_tank_logs::Column::VesselId.eq(equipment_id));
    paginate_select(
        select,
        query,
        bright_tank_logs::Column::Id,
        Order::Asc,
        BRIGHT_TANK_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_maintenance_logs(
    equipment_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<MaintenanceLogResponse>> {
    let conn = db::pool();
    find_or_404::<Equipment>(equipment_id, "Equipment", conn).await?;
    let select =
        MaintenanceLogs::find().filter(maintenance_logs::Column::EquipmentId.eq(equipment_id));
    paginate_select(
        select,
        query,
        maintenance_logs::Column::Id,
        Order::Asc,
        maint_service::SORT_FIELDS,
        conn,
    )
    .await
}
