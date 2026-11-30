use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::sales::customers::{
    CreateCustomerRequest, CustomerResponse, UpdateCustomerRequest,
};
use crate::dtos::v1::sales::sales_orders::SalesOrderResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::sales::customers as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("customers"))]
pub async fn list_customers(
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<CustomerResponse>> {
    json_ok(service::list(&query).await?)
}

#[endpoint(tags("customers"), status_codes(201, 400, 401, 409))]
pub async fn create_customer(
    payload: JsonBody<CreateCustomerRequest>,
    res: &mut Response,
) -> JsonResult<CustomerResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("customers"))]
pub async fn get_customer(id: PathParam<i32>) -> JsonResult<CustomerResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("customers"))]
pub async fn update_customer(
    id: PathParam<i32>,
    payload: JsonBody<UpdateCustomerRequest>,
) -> JsonResult<CustomerResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("customers"))]
pub async fn delete_customer(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("customers"))]
pub async fn list_customer_sales_orders(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SalesOrderResponse>> {
    json_ok(service::list_sales_orders(id.into_inner(), &query).await?)
}
