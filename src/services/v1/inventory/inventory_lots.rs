use chrono::NaiveDate;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, Order, QueryFilter, QueryOrder,
    Select, Set,
};
use validator::Validate;

use crate::dtos::v1::inventory::inventory_lots::{
    CreateInventoryLotRequest, ExpiringLotQuery, InventoryLotFilterQuery, InventoryLotResponse,
    UpdateInventoryLotRequest,
};
use crate::dtos::v1::production::DryHoppingLogResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    dry_hopping_logs, inventory_lots,
    prelude::{DryHoppingLogs, InventoryLots},
};
use crate::services::common::{
    apply_sort, delete_or_404, find_or_404, paginate_select, paginate_sorted,
};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, inventory_lots::Column)] = &[
    ("id", inventory_lots::Column::Id),
    ("ingredient_id", inventory_lots::Column::IngredientId),
    ("supplier_id", inventory_lots::Column::SupplierId),
    ("lot_number", inventory_lots::Column::LotNumber),
    ("quantity_received", inventory_lots::Column::QuantityReceived),
    ("received_date", inventory_lots::Column::ReceivedDate),
    ("expiration_date", inventory_lots::Column::ExpirationDate),
];

const DRY_HOPPING_SORT_FIELDS: &[(&str, dry_hopping_logs::Column)] = &[
    ("id", dry_hopping_logs::Column::Id),
    ("batch_id", dry_hopping_logs::Column::BatchId),
    ("amount", dry_hopping_logs::Column::Amount),
    ("addition_date", dry_hopping_logs::Column::AdditionDate),
];

fn validate_lot_dates(received_date: NaiveDate, expiration_date: NaiveDate) -> AppResult<()> {
    if expiration_date < received_date {
        return Err(AppError::bad_request(
            "expiration_date must be greater than or equal to received_date",
        ));
    }
    Ok(())
}

/// Applies FIFO ordering (`received_date ASC, expiration_date ASC, id ASC`) or FEFO (`expiration_date ASC, received_date ASC, id ASC`)
/// by default when `sort` is omitted, while supporting explicit `?sort=fifo`, `?sort=-fifo`, or any whitelisted column.
pub fn build_sorted_lot_select(
    select: Select<InventoryLots>,
    sort: Option<&str>,
    expiration_first: bool,
) -> AppResult<Select<InventoryLots>> {
    let raw = sort.map(str::trim).filter(|s| !s.is_empty());
    match raw {
        None => {
            if expiration_first {
                Ok(select
                    .order_by_asc(inventory_lots::Column::ExpirationDate)
                    .order_by_asc(inventory_lots::Column::ReceivedDate)
                    .order_by_asc(inventory_lots::Column::Id))
            } else {
                Ok(select
                    .order_by_asc(inventory_lots::Column::ReceivedDate)
                    .order_by_asc(inventory_lots::Column::ExpirationDate)
                    .order_by_asc(inventory_lots::Column::Id))
            }
        }
        Some("fifo") => Ok(select
            .order_by_asc(inventory_lots::Column::ReceivedDate)
            .order_by_asc(inventory_lots::Column::ExpirationDate)
            .order_by_asc(inventory_lots::Column::Id)),
        Some("-fifo") => Ok(select
            .order_by_desc(inventory_lots::Column::ReceivedDate)
            .order_by_desc(inventory_lots::Column::ExpirationDate)
            .order_by_desc(inventory_lots::Column::Id)),
        Some(_) => apply_sort(
            select,
            raw,
            inventory_lots::Column::ReceivedDate,
            Order::Asc,
            SORT_FIELDS,
        ),
    }
}

pub async fn paginate_lot_select(
    select: Select<InventoryLots>,
    query: &PaginationQuery,
    expiration_first: bool,
    conn: &DatabaseConnection,
) -> AppResult<PaginatedResponse<InventoryLotResponse>> {
    let sorted = build_sorted_lot_select(select, query.sort.as_deref(), expiration_first)?;
    paginate_sorted(sorted, query, conn).await
}

pub async fn list(
    query: &PaginationQuery,
    filter: &InventoryLotFilterQuery,
) -> AppResult<PaginatedResponse<InventoryLotResponse>> {
    let conn = db::pool();
    let mut select = InventoryLots::find();
    if let Some(ingredient_id) = filter.ingredient_id {
        select = select.filter(inventory_lots::Column::IngredientId.eq(ingredient_id));
    }
    if let Some(supplier_id) = filter.supplier_id {
        select = select.filter(inventory_lots::Column::SupplierId.eq(supplier_id));
    }
    if let Some(expiring_before) = filter.expiring_before {
        select = select.filter(inventory_lots::Column::ExpirationDate.lte(expiring_before));
    }
    let expiration_first = filter.fifo == Some(false) && filter.expiring_before.is_some();
    paginate_lot_select(select, query, expiration_first, conn).await
}

pub async fn list_expiring(
    query: &PaginationQuery,
    filter: &ExpiringLotQuery,
) -> AppResult<PaginatedResponse<InventoryLotResponse>> {
    let conn = db::pool();
    let mut select = InventoryLots::find();
    if let Some(before) = filter.before {
        select = select.filter(inventory_lots::Column::ExpirationDate.lte(before));
    }
    if let Some(ingredient_id) = filter.ingredient_id {
        select = select.filter(inventory_lots::Column::IngredientId.eq(ingredient_id));
    }
    if let Some(supplier_id) = filter.supplier_id {
        select = select.filter(inventory_lots::Column::SupplierId.eq(supplier_id));
    }
    paginate_lot_select(select, query, true, conn).await
}

pub async fn create(payload: CreateInventoryLotRequest) -> AppResult<InventoryLotResponse> {
    payload.validate()?;
    validate_lot_dates(payload.received_date, payload.expiration_date)?;
    let active = inventory_lots::ActiveModel {
        ingredient_id: Set(payload.ingredient_id),
        supplier_id: Set(payload.supplier_id),
        lot_number: Set(payload.lot_number.trim().to_owned()),
        quantity_received: Set(payload.quantity_received),
        received_date: Set(payload.received_date),
        expiration_date: Set(payload.expiration_date),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<InventoryLotResponse> {
    Ok(find_or_404::<InventoryLots>(id, "InventoryLot", db::pool())
        .await?
        .into())
}

pub async fn update(
    id: i32,
    payload: UpdateInventoryLotRequest,
) -> AppResult<InventoryLotResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<InventoryLots>(id, "InventoryLot", conn).await?;
    let effective_received = payload.received_date.unwrap_or(existing.received_date);
    let effective_expiration = payload.expiration_date.unwrap_or(existing.expiration_date);
    validate_lot_dates(effective_received, effective_expiration)?;

    let mut active: inventory_lots::ActiveModel = existing.into();
    if let Some(ingredient_id) = payload.ingredient_id {
        active.ingredient_id = Set(ingredient_id);
    }
    if let Some(supplier_id) = payload.supplier_id {
        active.supplier_id = Set(supplier_id);
    }
    if let Some(lot_number) = payload.lot_number {
        active.lot_number = Set(lot_number.trim().to_owned());
    }
    if let Some(quantity_received) = payload.quantity_received {
        active.quantity_received = Set(quantity_received);
    }
    if let Some(received_date) = payload.received_date {
        active.received_date = Set(received_date);
    }
    if let Some(expiration_date) = payload.expiration_date {
        active.expiration_date = Set(expiration_date);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<InventoryLots>(id, "InventoryLot", db::pool()).await
}

pub async fn list_dry_hopping_logs(
    lot_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<DryHoppingLogResponse>> {
    let conn = db::pool();
    find_or_404::<InventoryLots>(lot_id, "InventoryLot", conn).await?;
    let select = DryHoppingLogs::find().filter(dry_hopping_logs::Column::LotId.eq(lot_id));
    paginate_select(
        select,
        query,
        dry_hopping_logs::Column::Id,
        Order::Asc,
        DRY_HOPPING_SORT_FIELDS,
        conn,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::{DbBackend, QueryTrait};

    #[test]
    fn test_fifo_lot_sort_sql() {
        let default_sql = build_sorted_lot_select(InventoryLots::find(), None, false)
            .unwrap()
            .build(DbBackend::Postgres)
            .to_string();
        assert!(default_sql.contains(
            r#"ORDER BY "inventory_lots"."received_date" ASC, "inventory_lots"."expiration_date" ASC, "inventory_lots"."id" ASC"#
        ));

        let expiring_sql = build_sorted_lot_select(InventoryLots::find(), None, true)
            .unwrap()
            .build(DbBackend::Postgres)
            .to_string();
        assert!(expiring_sql.contains(
            r#"ORDER BY "inventory_lots"."expiration_date" ASC, "inventory_lots"."received_date" ASC, "inventory_lots"."id" ASC"#
        ));

        let bad_dates = validate_lot_dates(
            NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        );
        assert!(bad_dates.is_err());
    }
}
