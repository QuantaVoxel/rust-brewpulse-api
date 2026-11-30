use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::assets::maintenance_logs::MaintenanceLogResponse;
use crate::dtos::v1::operations::employees::{
    CreateEmployeeRequest, EmployeeFilterQuery, EmployeeResponse, UpdateEmployeeRequest,
};
use crate::dtos::v1::production::WasteLogResponse;
use crate::dtos::v1::quality::{LabTestResponse, SensoryResultResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    employees, lab_tests, maintenance_logs, sensory_results, waste_logs,
    prelude::{Employees, LabTests, MaintenanceLogs, SensoryResults, WasteLogs},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::assets::maintenance_logs as maint_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, employees::Column)] = &[
    ("id", employees::Column::Id),
    ("department_id", employees::Column::DepartmentId),
    ("first_name", employees::Column::FirstName),
    ("last_name", employees::Column::LastName),
    ("role", employees::Column::Role),
];

const LAB_TEST_SORT_FIELDS: &[(&str, lab_tests::Column)] = &[
    ("id", lab_tests::Column::Id),
    ("batch_id", lab_tests::Column::BatchId),
    ("parameter_id", lab_tests::Column::ParameterId),
    ("test_date", lab_tests::Column::TestDate),
    ("passed", lab_tests::Column::Passed),
];

const SENSORY_RESULT_SORT_FIELDS: &[(&str, sensory_results::Column)] = &[
    ("id", sensory_results::Column::Id),
    ("panel_id", sensory_results::Column::PanelId),
    ("score", sensory_results::Column::Score),
];

const WASTE_LOG_SORT_FIELDS: &[(&str, waste_logs::Column)] = &[
    ("id", waste_logs::Column::Id),
    ("batch_id", waste_logs::Column::BatchId),
    ("waste_date", waste_logs::Column::WasteDate),
    ("volume_lost_gallons", waste_logs::Column::VolumeLostGallons),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &EmployeeFilterQuery,
) -> AppResult<PaginatedResponse<EmployeeResponse>> {
    let conn = db::pool();
    let mut select = Employees::find();
    if let Some(department_id) = filter.department_id {
        select = select.filter(employees::Column::DepartmentId.eq(department_id));
    }
    if let Some(role) = filter.role.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(employees::Column::Role.eq(role));
    }
    paginate_select(select, query, employees::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateEmployeeRequest) -> AppResult<EmployeeResponse> {
    payload.validate()?;
    let active = employees::ActiveModel {
        department_id: Set(payload.department_id),
        first_name: Set(payload.first_name.trim().to_owned()),
        last_name: Set(payload.last_name.trim().to_owned()),
        role: Set(payload.role.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<EmployeeResponse> {
    Ok(find_or_404::<Employees>(id, "Employee", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateEmployeeRequest) -> AppResult<EmployeeResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Employees>(id, "Employee", conn).await?;
    let mut active: employees::ActiveModel = existing.into();
    if let Some(department_id) = payload.department_id {
        active.department_id = Set(department_id);
    }
    if let Some(first_name) = payload.first_name {
        active.first_name = Set(first_name.trim().to_owned());
    }
    if let Some(last_name) = payload.last_name {
        active.last_name = Set(last_name.trim().to_owned());
    }
    if let Some(role) = payload.role {
        active.role = Set(role.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Employees>(id, "Employee", db::pool()).await
}

pub async fn list_maintenance_logs(
    employee_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<MaintenanceLogResponse>> {
    let conn = db::pool();
    find_or_404::<Employees>(employee_id, "Employee", conn).await?;
    let select =
        MaintenanceLogs::find().filter(maintenance_logs::Column::EmployeeId.eq(employee_id));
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

pub async fn list_lab_tests(
    employee_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<LabTestResponse>> {
    let conn = db::pool();
    find_or_404::<Employees>(employee_id, "Employee", conn).await?;
    let select = LabTests::find().filter(lab_tests::Column::TesterId.eq(employee_id));
    paginate_select(
        select,
        query,
        lab_tests::Column::Id,
        Order::Asc,
        LAB_TEST_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_sensory_results(
    employee_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SensoryResultResponse>> {
    let conn = db::pool();
    find_or_404::<Employees>(employee_id, "Employee", conn).await?;
    let select =
        SensoryResults::find().filter(sensory_results::Column::EmployeeId.eq(employee_id));
    paginate_select(
        select,
        query,
        sensory_results::Column::Id,
        Order::Asc,
        SENSORY_RESULT_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_waste_logs(
    employee_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<WasteLogResponse>> {
    let conn = db::pool();
    find_or_404::<Employees>(employee_id, "Employee", conn).await?;
    let select = WasteLogs::find().filter(waste_logs::Column::EmployeeId.eq(employee_id));
    paginate_select(
        select,
        query,
        waste_logs::Column::Id,
        Order::Asc,
        WASTE_LOG_SORT_FIELDS,
        conn,
    )
    .await
}
