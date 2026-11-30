use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::operations::departments::{
    CreateDepartmentRequest, DepartmentFilterQuery, DepartmentResponse, UpdateDepartmentRequest,
};
use crate::dtos::v1::operations::employees::EmployeeResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    departments, employees,
    prelude::{Departments, Employees},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::operations::employees as emp_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, departments::Column)] = &[
    ("id", departments::Column::Id),
    ("brewery_id", departments::Column::BreweryId),
    ("name", departments::Column::Name),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &DepartmentFilterQuery,
) -> AppResult<PaginatedResponse<DepartmentResponse>> {
    let conn = db::pool();
    let mut select = Departments::find();
    if let Some(brewery_id) = filter.brewery_id {
        select = select.filter(departments::Column::BreweryId.eq(brewery_id));
    }
    paginate_select(select, query, departments::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateDepartmentRequest) -> AppResult<DepartmentResponse> {
    payload.validate()?;
    let active = departments::ActiveModel {
        brewery_id: Set(payload.brewery_id),
        name: Set(payload.name.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<DepartmentResponse> {
    Ok(find_or_404::<Departments>(id, "Department", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateDepartmentRequest) -> AppResult<DepartmentResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Departments>(id, "Department", conn).await?;
    let mut active: departments::ActiveModel = existing.into();
    if let Some(brewery_id) = payload.brewery_id {
        active.brewery_id = Set(brewery_id);
    }
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Departments>(id, "Department", db::pool()).await
}

pub async fn list_employees(
    department_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<EmployeeResponse>> {
    let conn = db::pool();
    find_or_404::<Departments>(department_id, "Department", conn).await?;
    let select = Employees::find().filter(employees::Column::DepartmentId.eq(department_id));
    paginate_select(
        select,
        query,
        employees::Column::Id,
        Order::Asc,
        emp_service::SORT_FIELDS,
        conn,
    )
    .await
}
