use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, Order, QueryFilter,
    QuerySelect, Set, TransactionTrait,
};
use validator::Validate;

use crate::dtos::v1::sales::sales_order_items::{
    CreateSalesOrderItemRequest, SalesOrderItemFilterQuery, SalesOrderItemResponse,
    UpdateSalesOrderItemRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    packaged_inventory,
    prelude::{PackagedInventory, SalesOrderItems, SalesOrders},
    sales_order_items, sales_orders,
};
use crate::services::common::{find_or_404, paginate_select};
use crate::services::v1::sales::sales_orders::compute_order_total;
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, sales_order_items::Column)] = &[
    ("id", sales_order_items::Column::Id),
    ("order_id", sales_order_items::Column::OrderId),
    (
        "packaged_inventory_id",
        sales_order_items::Column::PackagedInventoryId,
    ),
    (
        "quantity_ordered",
        sales_order_items::Column::QuantityOrdered,
    ),
    ("unit_price", sales_order_items::Column::UnitPrice),
];

/// Locks `packaged_inventory` row `inv_id` (`FOR UPDATE`) and adjusts `quantity_available` by `delta`.
/// Negative `delta` deducts stock (returning `409 Conflict` if insufficient); positive `delta` restores stock.
async fn adjust_inventory_stock(
    inv_id: i32,
    delta: i32,
    txn: &DatabaseTransaction,
) -> AppResult<()> {
    let inv = PackagedInventory::find_by_id(inv_id)
        .lock_exclusive()
        .one(txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("PackagedInventory {inv_id} not found")))?;

    let new_qty = inv
        .quantity_available
        .checked_add(delta)
        .ok_or_else(|| AppError::bad_request("quantity_available overflow"))?;
    if new_qty < 0 {
        return Err(AppError::conflict(format!(
            "Insufficient stock for packaged_inventory {inv_id}: available {}, requested {}",
            inv.quantity_available, -delta
        )));
    }

    let mut inv_active: packaged_inventory::ActiveModel = inv.into();
    inv_active.quantity_available = Set(new_qty);
    inv_active.update(txn).await?;
    Ok(())
}

async fn recalculate_order_total(order_id: i32, txn: &DatabaseTransaction) -> AppResult<()> {
    let order = SalesOrders::find_by_id(order_id)
        .one(txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SalesOrder {order_id} not found")))?;
    let items = SalesOrderItems::find()
        .filter(sales_order_items::Column::OrderId.eq(order_id))
        .all(txn)
        .await?;
    let pairs: Vec<(i32, rust_decimal::Decimal)> = items
        .into_iter()
        .map(|i| (i.quantity_ordered, i.unit_price))
        .collect();
    let new_total = compute_order_total(&pairs);

    let mut order_active: sales_orders::ActiveModel = order.into();
    order_active.total_amount = Set(new_total);
    order_active.update(txn).await?;
    Ok(())
}

pub async fn list(
    query: &PaginationQuery,
    filter: &SalesOrderItemFilterQuery,
) -> AppResult<PaginatedResponse<SalesOrderItemResponse>> {
    let conn = db::pool();
    let mut select = SalesOrderItems::find();
    if let Some(order_id) = filter.order_id {
        select = select.filter(sales_order_items::Column::OrderId.eq(order_id));
    }
    if let Some(packaged_inventory_id) = filter.packaged_inventory_id {
        select =
            select.filter(sales_order_items::Column::PackagedInventoryId.eq(packaged_inventory_id));
    }
    paginate_select(
        select,
        query,
        sales_order_items::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateSalesOrderItemRequest) -> AppResult<SalesOrderItemResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;

    adjust_inventory_stock(payload.packaged_inventory_id, -payload.quantity_ordered, &txn).await?;

    let active = sales_order_items::ActiveModel {
        order_id: Set(payload.order_id),
        packaged_inventory_id: Set(payload.packaged_inventory_id),
        quantity_ordered: Set(payload.quantity_ordered),
        unit_price: Set(payload.unit_price),
        ..Default::default()
    };
    let created = active.insert(&txn).await?;
    recalculate_order_total(payload.order_id, &txn).await?;
    txn.commit().await?;
    Ok(created.into())
}

pub async fn get(id: i32) -> AppResult<SalesOrderItemResponse> {
    Ok(
        find_or_404::<SalesOrderItems>(id, "SalesOrderItem", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateSalesOrderItemRequest,
) -> AppResult<SalesOrderItemResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;
    let existing = SalesOrderItems::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SalesOrderItem {id} not found")))?;

    let old_order_id = existing.order_id;
    let old_inv_id = existing.packaged_inventory_id;
    let old_qty = existing.quantity_ordered;

    let new_order_id = payload.order_id.unwrap_or(old_order_id);
    let new_inv_id = payload.packaged_inventory_id.unwrap_or(old_inv_id);
    let new_qty = payload.quantity_ordered.unwrap_or(old_qty);

    if new_inv_id == old_inv_id {
        let diff = new_qty - old_qty;
        if diff != 0 {
            adjust_inventory_stock(old_inv_id, -diff, &txn).await?;
        }
    } else if old_inv_id < new_inv_id {
        adjust_inventory_stock(old_inv_id, old_qty, &txn).await?;
        adjust_inventory_stock(new_inv_id, -new_qty, &txn).await?;
    } else {
        adjust_inventory_stock(new_inv_id, -new_qty, &txn).await?;
        adjust_inventory_stock(old_inv_id, old_qty, &txn).await?;
    }

    let mut active: sales_order_items::ActiveModel = existing.into();
    if let Some(order_id) = payload.order_id {
        active.order_id = Set(order_id);
    }
    if let Some(packaged_inventory_id) = payload.packaged_inventory_id {
        active.packaged_inventory_id = Set(packaged_inventory_id);
    }
    if let Some(quantity_ordered) = payload.quantity_ordered {
        active.quantity_ordered = Set(quantity_ordered);
    }
    if let Some(unit_price) = payload.unit_price {
        active.unit_price = Set(unit_price);
    }
    let updated = active.update(&txn).await?;

    recalculate_order_total(new_order_id, &txn).await?;
    if old_order_id != new_order_id {
        recalculate_order_total(old_order_id, &txn).await?;
    }

    txn.commit().await?;
    Ok(updated.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    let txn = db::pool().begin().await?;
    let existing = SalesOrderItems::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SalesOrderItem {id} not found")))?;

    let order_id = existing.order_id;
    let inv_id = existing.packaged_inventory_id;
    let qty = existing.quantity_ordered;

    SalesOrderItems::delete_by_id(id).exec(&txn).await?;
    adjust_inventory_stock(inv_id, qty, &txn).await?;
    recalculate_order_total(order_id, &txn).await?;

    txn.commit().await?;
    Ok(())
}
