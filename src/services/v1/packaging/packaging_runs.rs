use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, QuerySelect, Set,
    TransactionTrait,
};
use validator::Validate;

use crate::dtos::v1::packaging::packaged_inventory::PackagedInventoryResponse;
use crate::dtos::v1::packaging::packaging_runs::{
    CreatePackagingRunRequest, PackagingRunFilterQuery, PackagingRunResponse,
    UpdatePackagingRunRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    packaged_inventory, packaging_runs,
    prelude::{PackagedInventory, PackagingRuns},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::packaging::packaged_inventory as packaged_inv_service;
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, packaging_runs::Column)] = &[
    ("id", packaging_runs::Column::Id),
    ("batch_id", packaging_runs::Column::BatchId),
    ("packaging_type_id", packaging_runs::Column::PackagingTypeId),
    ("run_date", packaging_runs::Column::RunDate),
    ("quantity_packaged", packaging_runs::Column::QuantityPackaged),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &PackagingRunFilterQuery,
) -> AppResult<PaginatedResponse<PackagingRunResponse>> {
    let conn = db::pool();
    let mut select = PackagingRuns::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(packaging_runs::Column::BatchId.eq(batch_id));
    }
    if let Some(packaging_type_id) = filter.packaging_type_id {
        select = select.filter(packaging_runs::Column::PackagingTypeId.eq(packaging_type_id));
    }
    paginate_select(
        select,
        query,
        packaging_runs::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

/// Creates a `packaging_runs` record and, when `warehouse_location` is provided,
/// atomically initializes or increments `packaged_inventory.quantity_available`
/// for `(packaging_run_id, warehouse_location)` in the same transaction.
pub async fn create(payload: CreatePackagingRunRequest) -> AppResult<PackagingRunResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;
    let active = packaging_runs::ActiveModel {
        batch_id: Set(payload.batch_id),
        packaging_type_id: Set(payload.packaging_type_id),
        run_date: Set(payload.run_date),
        quantity_packaged: Set(payload.quantity_packaged),
        ..Default::default()
    };
    let created = active.insert(&txn).await?;

    if let Some(raw_location) = payload.warehouse_location {
        let location = raw_location.trim().to_owned();
        if let Some(existing_inv) = PackagedInventory::find()
            .filter(packaged_inventory::Column::PackagingRunId.eq(created.id))
            .filter(packaged_inventory::Column::WarehouseLocation.eq(location.clone()))
            .lock_exclusive()
            .one(&txn)
            .await?
        {
            let new_qty = existing_inv
                .quantity_available
                .checked_add(created.quantity_packaged)
                .ok_or_else(|| AppError::bad_request("quantity_available overflow"))?;
            let mut inv_active: packaged_inventory::ActiveModel = existing_inv.into();
            inv_active.quantity_available = Set(new_qty);
            inv_active.update(&txn).await?;
        } else {
            let inv_active = packaged_inventory::ActiveModel {
                packaging_run_id: Set(created.id),
                warehouse_location: Set(location),
                quantity_available: Set(created.quantity_packaged),
                ..Default::default()
            };
            inv_active.insert(&txn).await?;
        }
    }

    txn.commit().await?;
    Ok(created.into())
}

pub async fn get(id: i32) -> AppResult<PackagingRunResponse> {
    Ok(
        find_or_404::<PackagingRuns>(id, "PackagingRun", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdatePackagingRunRequest,
) -> AppResult<PackagingRunResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<PackagingRuns>(id, "PackagingRun", conn).await?;
    let mut active: packaging_runs::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(packaging_type_id) = payload.packaging_type_id {
        active.packaging_type_id = Set(packaging_type_id);
    }
    if let Some(run_date) = payload.run_date {
        active.run_date = Set(run_date);
    }
    if let Some(quantity_packaged) = payload.quantity_packaged {
        active.quantity_packaged = Set(quantity_packaged);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<PackagingRuns>(id, "PackagingRun", db::pool()).await
}

pub async fn list_packaged_inventories(
    packaging_run_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<PackagedInventoryResponse>> {
    let conn = db::pool();
    find_or_404::<PackagingRuns>(packaging_run_id, "PackagingRun", conn).await?;
    let select = PackagedInventory::find()
        .filter(packaged_inventory::Column::PackagingRunId.eq(packaging_run_id));
    paginate_select(
        select,
        query,
        packaged_inventory::Column::Id,
        Order::Asc,
        packaged_inv_service::SORT_FIELDS,
        conn,
    )
    .await
}
