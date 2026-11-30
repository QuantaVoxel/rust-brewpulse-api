use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::sales::customers::{
    CreateCustomerRequest, CustomerResponse, UpdateCustomerRequest,
};
use crate::dtos::v1::sales::sales_orders::SalesOrderResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    customers,
    prelude::{Customers, SalesOrders},
    sales_orders,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::sales::sales_orders as sales_order_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, customers::Column)] = &[
    ("id", customers::Column::Id),
    ("name", customers::Column::Name),
    ("contact_email", customers::Column::ContactEmail),
];

pub async fn list(query: &PaginationQuery) -> AppResult<PaginatedResponse<CustomerResponse>> {
    paginate_select(
        Customers::find(),
        query,
        customers::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        db::pool(),
    )
    .await
}

pub async fn create(payload: CreateCustomerRequest) -> AppResult<CustomerResponse> {
    payload.validate()?;
    let active = customers::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        contact_email: Set(payload.contact_email.trim().to_owned()),
        shipping_address: Set(payload.shipping_address.trim().to_owned()),
        billing_address: Set(payload.billing_address.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<CustomerResponse> {
    Ok(find_or_404::<Customers>(id, "Customer", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateCustomerRequest) -> AppResult<CustomerResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Customers>(id, "Customer", conn).await?;
    let mut active: customers::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(contact_email) = payload.contact_email {
        active.contact_email = Set(contact_email.trim().to_owned());
    }
    if let Some(shipping_address) = payload.shipping_address {
        active.shipping_address = Set(shipping_address.trim().to_owned());
    }
    if let Some(billing_address) = payload.billing_address {
        active.billing_address = Set(billing_address.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Customers>(id, "Customer", db::pool()).await
}

pub async fn list_sales_orders(
    customer_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SalesOrderResponse>> {
    let conn = db::pool();
    find_or_404::<Customers>(customer_id, "Customer", conn).await?;
    let select = SalesOrders::find().filter(sales_orders::Column::CustomerId.eq(customer_id));
    paginate_select(
        select,
        query,
        sales_orders::Column::Id,
        Order::Asc,
        sales_order_service::SORT_FIELDS,
        conn,
    )
    .await
}
