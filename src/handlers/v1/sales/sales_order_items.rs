use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::sales::sales_order_items::{
    CreateSalesOrderItemRequest, SalesOrderItemFilterQuery, SalesOrderItemResponse,
    UpdateSalesOrderItemRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::sales::sales_order_items as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("sales-order-items"))]
pub async fn list_sales_order_items(
    query: PaginationQuery,
    filter: SalesOrderItemFilterQuery,
) -> JsonResult<PaginatedResponse<SalesOrderItemResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("sales-order-items"), status_codes(201, 400, 401, 404, 409))]
pub async fn create_sales_order_item(
    payload: JsonBody<CreateSalesOrderItemRequest>,
    res: &mut Response,
) -> JsonResult<SalesOrderItemResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("sales-order-items"))]
pub async fn get_sales_order_item(id: PathParam<i32>) -> JsonResult<SalesOrderItemResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("sales-order-items"))]
pub async fn update_sales_order_item(
    id: PathParam<i32>,
    payload: JsonBody<UpdateSalesOrderItemRequest>,
) -> JsonResult<SalesOrderItemResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("sales-order-items"))]
pub async fn delete_sales_order_item(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}
