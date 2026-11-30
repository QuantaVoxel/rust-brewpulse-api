use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::inventory::inventory_lots::InventoryLotResponse;
use crate::dtos::v1::inventory::suppliers::{
    CreateSupplierRequest, SupplierFilterQuery, SupplierResponse, UpdateSupplierRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    inventory_lots,
    prelude::{InventoryLots, Suppliers},
    suppliers,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::inventory::inventory_lots as lot_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, suppliers::Column)] = &[
    ("id", suppliers::Column::Id),
    ("name", suppliers::Column::Name),
    ("contact_name", suppliers::Column::ContactName),
    ("email", suppliers::Column::Email),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &SupplierFilterQuery,
) -> AppResult<PaginatedResponse<SupplierResponse>> {
    let conn = db::pool();
    let mut select = Suppliers::find();
    if let Some(name) = filter.name.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(suppliers::Column::Name.contains(name));
    }
    if let Some(email) = filter.email.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(suppliers::Column::Email.eq(email));
    }
    paginate_select(select, query, suppliers::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateSupplierRequest) -> AppResult<SupplierResponse> {
    payload.validate()?;
    let active = suppliers::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        contact_name: Set(payload.contact_name.trim().to_owned()),
        email: Set(payload.email.trim().to_owned()),
        phone: Set(payload.phone.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<SupplierResponse> {
    Ok(find_or_404::<Suppliers>(id, "Supplier", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateSupplierRequest) -> AppResult<SupplierResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Suppliers>(id, "Supplier", conn).await?;
    let mut active: suppliers::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(contact_name) = payload.contact_name {
        active.contact_name = Set(contact_name.trim().to_owned());
    }
    if let Some(email) = payload.email {
        active.email = Set(email.trim().to_owned());
    }
    if let Some(phone) = payload.phone {
        active.phone = Set(phone.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Suppliers>(id, "Supplier", db::pool()).await
}

pub async fn list_inventory_lots(
    supplier_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<InventoryLotResponse>> {
    let conn = db::pool();
    find_or_404::<Suppliers>(supplier_id, "Supplier", conn).await?;
    let select = InventoryLots::find().filter(inventory_lots::Column::SupplierId.eq(supplier_id));
    lot_service::paginate_lot_select(select, query, false, conn).await
}
