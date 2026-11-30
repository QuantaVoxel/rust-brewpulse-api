use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::packaging::packaged_inventory::{
    CreatePackagedInventoryRequest, PackagedInventoryFilterQuery, PackagedInventoryResponse,
    UpdatePackagedInventoryRequest,
};
use crate::dtos::v1::sales::sales_order_items::SalesOrderItemResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    packaged_inventory,
    prelude::{PackagedInventory, SalesOrderItems},
    sales_order_items,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::sales::sales_order_items as order_item_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, packaged_inventory::Column)] = &[
    ("id", packaged_inventory::Column::Id),
    ("packaging_run_id", packaged_inventory::Column::PackagingRunId),
    (
        "warehouse_location",
        packaged_inventory::Column::WarehouseLocation,
    ),
    (
        "quantity_available",
        packaged_inventory::Column::QuantityAvailable,
    ),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &PackagedInventoryFilterQuery,
) -> AppResult<PaginatedResponse<PackagedInventoryResponse>> {
    let conn = db::pool();
    let mut select = PackagedInventory::find();
    if let Some(packaging_run_id) = filter.packaging_run_id {
        select = select.filter(packaged_inventory::Column::PackagingRunId.eq(packaging_run_id));
    }
    if let Some(ref loc) = filter.warehouse_location {
        let trimmed = loc.trim();
        if !trimmed.is_empty() {
            select = select.filter(packaged_inventory::Column::WarehouseLocation.eq(trimmed));
        }
    }
    if let Some(in_stock) = filter.in_stock {
        if in_stock {
            select = select.filter(packaged_inventory::Column::QuantityAvailable.gt(0));
        } else {
            select = select.filter(packaged_inventory::Column::QuantityAvailable.eq(0));
        }
    }
    paginate_select(
        select,
        query,
        packaged_inventory::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(
    payload: CreatePackagedInventoryRequest,
) -> AppResult<PackagedInventoryResponse> {
    payload.validate()?;
    let active = packaged_inventory::ActiveModel {
        packaging_run_id: Set(payload.packaging_run_id),
        warehouse_location: Set(payload.warehouse_location.trim().to_owned()),
        quantity_available: Set(payload.quantity_available),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<PackagedInventoryResponse> {
    Ok(
        find_or_404::<PackagedInventory>(id, "PackagedInventory", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdatePackagedInventoryRequest,
) -> AppResult<PackagedInventoryResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<PackagedInventory>(id, "PackagedInventory", conn).await?;
    let mut active: packaged_inventory::ActiveModel = existing.into();
    if let Some(packaging_run_id) = payload.packaging_run_id {
        active.packaging_run_id = Set(packaging_run_id);
    }
    if let Some(warehouse_location) = payload.warehouse_location {
        active.warehouse_location = Set(warehouse_location.trim().to_owned());
    }
    if let Some(quantity_available) = payload.quantity_available {
        active.quantity_available = Set(quantity_available);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<PackagedInventory>(id, "PackagedInventory", db::pool()).await
}

pub async fn list_sales_order_items(
    packaged_inventory_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SalesOrderItemResponse>> {
    let conn = db::pool();
    find_or_404::<PackagedInventory>(packaged_inventory_id, "PackagedInventory", conn).await?;
    let select = SalesOrderItems::find()
        .filter(sales_order_items::Column::PackagedInventoryId.eq(packaged_inventory_id));
    paginate_select(
        select,
        query,
        sales_order_items::Column::Id,
        Order::Asc,
        order_item_service::SORT_FIELDS,
        conn,
    )
    .await
}
