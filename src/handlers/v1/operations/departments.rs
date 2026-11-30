use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::operations::departments::{
    CreateDepartmentRequest, DepartmentFilterQuery, DepartmentResponse, UpdateDepartmentRequest,
};
use crate::dtos::v1::operations::employees::EmployeeResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::operations::departments as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("departments"))]
pub async fn list_departments(
    query: PaginationQuery,
    filter: DepartmentFilterQuery,
) -> JsonResult<PaginatedResponse<DepartmentResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("departments"), status_codes(201, 400, 401, 409))]
pub async fn create_department(
    payload: JsonBody<CreateDepartmentRequest>,
    res: &mut Response,
) -> JsonResult<DepartmentResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("departments"))]
pub async fn get_department(id: PathParam<i32>) -> JsonResult<DepartmentResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("departments"))]
pub async fn update_department(
    id: PathParam<i32>,
    payload: JsonBody<UpdateDepartmentRequest>,
) -> JsonResult<DepartmentResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("departments"))]
pub async fn delete_department(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("departments"))]
pub async fn list_department_employees(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<EmployeeResponse>> {
    json_ok(service::list_employees(id.into_inner(), &query).await?)
}
