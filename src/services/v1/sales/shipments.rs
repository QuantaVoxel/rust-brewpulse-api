use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::sales::shipments::{
    CreateShipmentRequest, ShipmentFilterQuery, ShipmentResponse, UpdateShipmentRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{prelude::Shipments, shipments};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, shipments::Column)] = &[
    ("id", shipments::Column::Id),
    ("order_id", shipments::Column::OrderId),
    ("ship_date", shipments::Column::ShipDate),
    ("tracking_number", shipments::Column::TrackingNumber),
    ("carrier", shipments::Column::Carrier),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &ShipmentFilterQuery,
) -> AppResult<PaginatedResponse<ShipmentResponse>> {
    let conn = db::pool();
    let mut select = Shipments::find();
    if let Some(order_id) = filter.order_id {
        select = select.filter(shipments::Column::OrderId.eq(order_id));
    }
    if let Some(ref carrier) = filter.carrier {
        let trimmed = carrier.trim();
        if !trimmed.is_empty() {
            select = select.filter(shipments::Column::Carrier.eq(trimmed));
        }
    }
    paginate_select(
        select,
        query,
        shipments::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateShipmentRequest) -> AppResult<ShipmentResponse> {
    payload.validate()?;
    let active = shipments::ActiveModel {
        order_id: Set(payload.order_id),
        ship_date: Set(payload.ship_date),
        tracking_number: Set(payload.tracking_number.trim().to_owned()),
        carrier: Set(payload.carrier.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<ShipmentResponse> {
    Ok(find_or_404::<Shipments>(id, "Shipment", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateShipmentRequest) -> AppResult<ShipmentResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Shipments>(id, "Shipment", conn).await?;
    let mut active: shipments::ActiveModel = existing.into();
    if let Some(order_id) = payload.order_id {
        active.order_id = Set(order_id);
    }
    if let Some(ship_date) = payload.ship_date {
        active.ship_date = Set(ship_date);
    }
    if let Some(tracking_number) = payload.tracking_number {
        active.tracking_number = Set(tracking_number.trim().to_owned());
    }
    if let Some(carrier) = payload.carrier {
        active.carrier = Set(carrier.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Shipments>(id, "Shipment", db::pool()).await
}
