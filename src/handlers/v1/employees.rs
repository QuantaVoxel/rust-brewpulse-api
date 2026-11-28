use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::employees::{CreateEmployeeRequest, EmployeeFilterQuery, UpdateEmployeeRequest};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{employees, lab_tests, maintenance_logs, sensory_results, waste_logs};
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("employees"))]
pub async fn list_employees(
    query: PaginationQuery,
    filter: EmployeeFilterQuery,
) -> JsonResult<PaginatedResponse<employees::Model>> {
    json_ok(services::employees::list(&query, &filter).await?)
}

#[endpoint(tags("employees"), status_codes(201, 400, 401, 409))]
pub async fn create_employee(
    payload: JsonBody<CreateEmployeeRequest>,
    res: &mut Response,
) -> JsonResult<employees::Model> {
    let model = services::employees::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("employees"))]
pub async fn get_employee(id: PathParam<i32>) -> JsonResult<employees::Model> {
    json_ok(services::employees::get(id.into_inner()).await?)
}

#[endpoint(tags("employees"))]
pub async fn update_employee(
    id: PathParam<i32>,
    payload: JsonBody<UpdateEmployeeRequest>,
) -> JsonResult<employees::Model> {
    json_ok(services::employees::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("employees"))]
pub async fn delete_employee(id: PathParam<i32>) -> EmptyResult {
    services::employees::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("employees"))]
pub async fn list_employee_maintenance_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<maintenance_logs::Model>> {
    json_ok(services::employees::list_maintenance_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_lab_tests(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<lab_tests::Model>> {
    json_ok(services::employees::list_lab_tests(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_sensory_results(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<sensory_results::Model>> {
    json_ok(services::employees::list_sensory_results(id.into_inner(), &query).await?)
}

#[endpoint(tags("employees"))]
pub async fn list_employee_waste_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<waste_logs::Model>> {
    json_ok(services::employees::list_waste_logs(id.into_inner(), &query).await?)
}
