use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::assets::maintenance_logs::{
    CreateMaintenanceLogRequest, MaintenanceLogFilterQuery, MaintenanceLogResponse,
    UpdateMaintenanceLogRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{maintenance_logs, prelude::MaintenanceLogs};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, maintenance_logs::Column)] = &[
    ("id", maintenance_logs::Column::Id),
    ("equipment_id", maintenance_logs::Column::EquipmentId),
    ("employee_id", maintenance_logs::Column::EmployeeId),
    ("maintenance_date", maintenance_logs::Column::MaintenanceDate),
    ("cost", maintenance_logs::Column::Cost),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &MaintenanceLogFilterQuery,
) -> AppResult<PaginatedResponse<MaintenanceLogResponse>> {
    if let (Some(start), Some(end)) = (filter.start_date, filter.end_date)
        && start > end
    {
        return Err(AppError::bad_request(
            "start_date must be less than or equal to end_date",
        ));
    }

    let conn = db::pool();
    let mut select = MaintenanceLogs::find();
    if let Some(equipment_id) = filter.equipment_id {
        select = select.filter(maintenance_logs::Column::EquipmentId.eq(equipment_id));
    }
    if let Some(employee_id) = filter.employee_id {
        select = select.filter(maintenance_logs::Column::EmployeeId.eq(employee_id));
    }
    if let Some(start_date) = filter.start_date {
        select = select.filter(maintenance_logs::Column::MaintenanceDate.gte(start_date));
    }
    if let Some(end_date) = filter.end_date {
        select = select.filter(maintenance_logs::Column::MaintenanceDate.lte(end_date));
    }

    paginate_select(
        select,
        query,
        maintenance_logs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateMaintenanceLogRequest) -> AppResult<MaintenanceLogResponse> {
    payload.validate()?;
    let active = maintenance_logs::ActiveModel {
        equipment_id: Set(payload.equipment_id),
        employee_id: Set(payload.employee_id),
        maintenance_date: Set(payload.maintenance_date),
        description: Set(payload.description.trim().to_owned()),
        cost: Set(payload.cost),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<MaintenanceLogResponse> {
    Ok(find_or_404::<MaintenanceLogs>(id, "MaintenanceLog", db::pool()).await?.into())
}

pub async fn update(
    id: i32,
    payload: UpdateMaintenanceLogRequest,
) -> AppResult<MaintenanceLogResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<MaintenanceLogs>(id, "MaintenanceLog", conn).await?;
    let mut active: maintenance_logs::ActiveModel = existing.into();
    if let Some(equipment_id) = payload.equipment_id {
        active.equipment_id = Set(equipment_id);
    }
    if let Some(employee_id) = payload.employee_id {
        active.employee_id = Set(employee_id);
    }
    if let Some(maintenance_date) = payload.maintenance_date {
        active.maintenance_date = Set(maintenance_date);
    }
    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_owned());
    }
    if let Some(cost) = payload.cost {
        active.cost = Set(cost);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<MaintenanceLogs>(id, "MaintenanceLog", db::pool()).await
}
