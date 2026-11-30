use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::sales::sales_order_items::SalesOrderItemResponse;
use crate::dtos::v1::sales::sales_orders::{
    CreateSalesOrderRequest, SalesOrderFilterQuery, SalesOrderResponse, UpdateSalesOrderRequest,
};
use crate::dtos::v1::sales::shipments::ShipmentResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::sales::sales_orders as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("sales-orders"))]
pub async fn list_sales_orders(
    query: PaginationQuery,
    filter: SalesOrderFilterQuery,
) -> JsonResult<PaginatedResponse<SalesOrderResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("sales-orders"), status_codes(201, 400, 401, 404, 409))]
pub async fn create_sales_order(
    payload: JsonBody<CreateSalesOrderRequest>,
    res: &mut Response,
) -> JsonResult<SalesOrderResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("sales-orders"))]
pub async fn get_sales_order(id: PathParam<i32>) -> JsonResult<SalesOrderResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("sales-orders"))]
pub async fn update_sales_order(
    id: PathParam<i32>,
    payload: JsonBody<UpdateSalesOrderRequest>,
) -> JsonResult<SalesOrderResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("sales-orders"))]
pub async fn delete_sales_order(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("sales-orders"))]
pub async fn list_sales_order_items(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SalesOrderItemResponse>> {
    json_ok(service::list_items(id.into_inner(), &query).await?)
}

#[endpoint(tags("sales-orders"))]
pub async fn list_sales_order_shipments(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<ShipmentResponse>> {
    json_ok(service::list_shipments(id.into_inner(), &query).await?)
}
