use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::departments::{
    CreateDepartmentRequest, DepartmentFilterQuery, UpdateDepartmentRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{departments, employees};
use crate::services;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("departments"))]
pub async fn list_departments(
    query: PaginationQuery,
    filter: DepartmentFilterQuery,
) -> JsonResult<PaginatedResponse<departments::Model>> {
    json_ok(services::departments::list(&query, &filter).await?)
}

#[endpoint(tags("departments"), status_codes(201, 400, 401, 409))]
pub async fn create_department(
    payload: JsonBody<CreateDepartmentRequest>,
    res: &mut Response,
) -> JsonResult<departments::Model> {
    let model = services::departments::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(model)
}

#[endpoint(tags("departments"))]
pub async fn get_department(id: PathParam<i32>) -> JsonResult<departments::Model> {
    json_ok(services::departments::get(id.into_inner()).await?)
}

#[endpoint(tags("departments"))]
pub async fn update_department(
    id: PathParam<i32>,
    payload: JsonBody<UpdateDepartmentRequest>,
) -> JsonResult<departments::Model> {
    json_ok(services::departments::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("departments"))]
pub async fn delete_department(id: PathParam<i32>) -> EmptyResult {
    services::departments::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("departments"))]
pub async fn list_department_employees(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<employees::Model>> {
    json_ok(services::departments::list_employees(id.into_inner(), &query).await?)
}
