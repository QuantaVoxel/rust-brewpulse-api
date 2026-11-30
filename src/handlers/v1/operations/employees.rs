use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::assets::maintenance_logs::MaintenanceLogResponse;
use crate::dtos::v1::operations::employees::{
    CreateEmployeeRequest, EmployeeFilterQuery, EmployeeResponse, UpdateEmployeeRequest,
};
use crate::dtos::v1::production::WasteLogResponse;
use crate::dtos::v1::quality::{LabTestResponse, SensoryResultResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::operations::employees as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("employees"))]
pub async fn list_employees(
    query: PaginationQuery,
    filter: EmployeeFilterQuery,
) -> JsonResult<PaginatedResponse<EmployeeResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("employees"), status_codes(201, 400, 401, 409))]
pub async fn create_employee(
    payload: JsonBody<CreateEmployeeRequest>,
    res: &mut Response,
) -> JsonResult<EmployeeResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("employees"))]
pub async fn get_employee(id: PathParam<i32>) -> JsonResult<EmployeeResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("employees"))]
pub async fn update_employee(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEmployeeRequest>,
) -> JsonResult<EmployeeResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("employees"))]
pub async fn delete_employee(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("employees"))]
pub async fn list_employee_maintenance_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<MaintenanceLogResponse>> {
    json_ok(service::list_maintenance_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_lab_tests(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<LabTestResponse>> {
    json_ok(service::list_lab_tests(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_sensory_results(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SensoryResultResponse>> {
    json_ok(service::list_sensory_results(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_waste_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<WasteLogResponse>> {
    json_ok(service::list_waste_logs(id.into_inner(), &query).await?)
}
