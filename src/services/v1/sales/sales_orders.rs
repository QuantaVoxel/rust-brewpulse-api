use std::collections::{BTreeSet, HashMap};

use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, QuerySelect, Set,
    TransactionTrait,
};
use validator::Validate;

use crate::dtos::v1::sales::sales_order_items::SalesOrderItemResponse;
use crate::dtos::v1::sales::sales_orders::{
    CreateSalesOrderRequest, SalesOrderFilterQuery, SalesOrderResponse, UpdateSalesOrderRequest,
};
use crate::dtos::v1::sales::shipments::ShipmentResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    packaged_inventory,
    prelude::{PackagedInventory, SalesOrderItems, SalesOrders, Shipments},
    sales_order_items, sales_orders, shipments,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::sales::sales_order_items as order_item_service;
use crate::services::v1::sales::shipments as shipment_service;
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, sales_orders::Column)] = &[
    ("id", sales_orders::Column::Id),
    ("customer_id", sales_orders::Column::CustomerId),
    ("order_date", sales_orders::Column::OrderDate),
    ("total_amount", sales_orders::Column::TotalAmount),
];

/// Computes `SUM(quantity_ordered * unit_price)` rounded to 2 decimal places (`DECIMAL(10,2)`).
pub fn compute_order_total(items: &[(i32, Decimal)]) -> Decimal {
    items
        .iter()
        .map(|(qty, price)| Decimal::from(*qty) * *price)
        .sum::<Decimal>()
        .round_dp(2)
}

pub async fn list(
    query: &PaginationQuery,
    filter: &SalesOrderFilterQuery,
) -> AppResult<PaginatedResponse<SalesOrderResponse>> {
    let conn = db::pool();
    let mut select = SalesOrders::find();
    if let Some(customer_id) = filter.customer_id {
        select = select.filter(sales_orders::Column::CustomerId.eq(customer_id));
    }
    paginate_select(
        select,
        query,
        sales_orders::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

/// Creates a `sales_orders` record and optional nested `items[]` in a single DB transaction.
/// Locks all referenced `packaged_inventory` rows (`FOR UPDATE`) in deterministic ID order,
/// verifies `quantity_available >= quantity_ordered` (409 Conflict if insufficient),
/// decrements stock, inserts `sales_order_items`, and computes `total_amount` server-side.
pub async fn create(payload: CreateSalesOrderRequest) -> AppResult<SalesOrderResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;

    let order_active = sales_orders::ActiveModel {
        customer_id: Set(payload.customer_id),
        order_date: Set(payload.order_date),
        total_amount: Set(Decimal::ZERO),
        ..Default::default()
    };
    let created_order = order_active.insert(&txn).await?;

    if payload.items.is_empty() {
        txn.commit().await?;
        return Ok(created_order.into());
    }

    // Lock distinct inventory rows in sorted ID order to prevent deadlocks
    let distinct_inv_ids: BTreeSet<i32> = payload
        .items
        .iter()
        .map(|i| i.packaged_inventory_id)
        .collect();
    let mut locked_models: HashMap<i32, packaged_inventory::Model> =
        HashMap::with_capacity(distinct_inv_ids.len());
    for inv_id in distinct_inv_ids {
        let model = PackagedInventory::find_by_id(inv_id)
            .lock_exclusive()
            .one(&txn)
            .await?
            .ok_or_else(|| AppError::not_found(format!("PackagedInventory {inv_id} not found")))?;
        locked_models.insert(inv_id, model);
    }

    let mut remaining: HashMap<i32, i32> = locked_models
        .iter()
        .map(|(&id, m)| (id, m.quantity_available))
        .collect();
    let mut totals_input: Vec<(i32, Decimal)> = Vec::with_capacity(payload.items.len());

    for item in payload.items {
        let avail = remaining
            .get_mut(&item.packaged_inventory_id)
            .ok_or_else(|| {
                AppError::not_found(format!(
                    "PackagedInventory {} not found",
                    item.packaged_inventory_id
                ))
            })?;
        if *avail < item.quantity_ordered {
            return Err(AppError::conflict(format!(
                "Insufficient stock for packaged_inventory {}: available {}, requested {}",
                item.packaged_inventory_id, *avail, item.quantity_ordered
            )));
        }
        *avail -= item.quantity_ordered;
        totals_input.push((item.quantity_ordered, item.unit_price));

        let item_active = sales_order_items::ActiveModel {
            order_id: Set(created_order.id),
            packaged_inventory_id: Set(item.packaged_inventory_id),
            quantity_ordered: Set(item.quantity_ordered),
            unit_price: Set(item.unit_price),
            ..Default::default()
        };
        item_active.insert(&txn).await?;
    }

    for (inv_id, model) in locked_models {
        let new_qty = remaining[&inv_id];
        if new_qty != model.quantity_available {
            let mut inv_active: packaged_inventory::ActiveModel = model.into();
            inv_active.quantity_available = Set(new_qty);
            inv_active.update(&txn).await?;
        }
    }

    let total_amount = compute_order_total(&totals_input);
    let mut order_update: sales_orders::ActiveModel = created_order.into();
    order_update.total_amount = Set(total_amount);
    let updated_order = order_update.update(&txn).await?;

    txn.commit().await?;
    Ok(updated_order.into())
}

pub async fn get(id: i32) -> AppResult<SalesOrderResponse> {
    Ok(find_or_404::<SalesOrders>(id, "SalesOrder", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateSalesOrderRequest) -> AppResult<SalesOrderResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<SalesOrders>(id, "SalesOrder", conn).await?;
    let mut active: sales_orders::ActiveModel = existing.into();
    if let Some(customer_id) = payload.customer_id {
        active.customer_id = Set(customer_id);
    }
    if let Some(order_date) = payload.order_date {
        active.order_date = Set(order_date);
    }
    if let Some(total_amount) = payload.total_amount {
        active.total_amount = Set(total_amount);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<SalesOrders>(id, "SalesOrder", db::pool()).await
}

pub async fn list_items(
    order_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SalesOrderItemResponse>> {
    let conn = db::pool();
    find_or_404::<SalesOrders>(order_id, "SalesOrder", conn).await?;
    let select = SalesOrderItems::find().filter(sales_order_items::Column::OrderId.eq(order_id));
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

pub async fn list_shipments(
    order_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<ShipmentResponse>> {
    let conn = db::pool();
    find_or_404::<SalesOrders>(order_id, "SalesOrder", conn).await?;
    let select = Shipments::find().filter(shipments::Column::OrderId.eq(order_id));
    paginate_select(
        select,
        query,
        shipments::Column::Id,
        Order::Asc,
        shipment_service::SORT_FIELDS,
        conn,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_compute_order_total() {
        assert_eq!(compute_order_total(&[]), Decimal::ZERO);
        let items = vec![
            (3, Decimal::from_str("45.50").unwrap()),
            (2, Decimal::from_str("12.25").unwrap()),
        ];
        assert_eq!(
            compute_order_total(&items),
            Decimal::from_str("161.00").unwrap()
        );
    }
}
