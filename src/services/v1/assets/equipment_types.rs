use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::assets::equipment::EquipmentResponse;
use crate::dtos::v1::assets::equipment_types::{
    CreateEquipmentTypeRequest, EquipmentTypeResponse, UpdateEquipmentTypeRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    equipment, equipment_types,
    prelude::{Equipment, EquipmentTypes},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::assets::equipment as equip_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, equipment_types::Column)] = &[
    ("id", equipment_types::Column::Id),
    ("name", equipment_types::Column::Name),
];

pub async fn list(query: &PaginationQuery) -> AppResult<PaginatedResponse<EquipmentTypeResponse>> {
    paginate_select(
        EquipmentTypes::find(),
        query,
        equipment_types::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        db::pool(),
    )
    .await
}

pub async fn create(payload: CreateEquipmentTypeRequest) -> AppResult<EquipmentTypeResponse> {
    payload.validate()?;
    let active = equipment_types::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        description: Set(payload.description.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<EquipmentTypeResponse> {
    Ok(find_or_404::<EquipmentTypes>(id, "EquipmentType", db::pool()).await?.into())
}

pub async fn update(
    id: i32,
    payload: UpdateEquipmentTypeRequest,
) -> AppResult<EquipmentTypeResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<EquipmentTypes>(id, "EquipmentType", conn).await?;
    let mut active: equipment_types::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(description) = payload.description {
        active.description = Set(description.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<EquipmentTypes>(id, "EquipmentType", db::pool()).await
}

pub async fn list_equipment(
    type_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<EquipmentResponse>> {
    let conn = db::pool();
    find_or_404::<EquipmentTypes>(type_id, "EquipmentType", conn).await?;
    let select = Equipment::find().filter(equipment::Column::TypeId.eq(type_id));
    paginate_select(
        select,
        query,
        equipment::Column::Id,
        Order::Asc,
        equip_service::SORT_FIELDS,
        conn,
    )
    .await
}
