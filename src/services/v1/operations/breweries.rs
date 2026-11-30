use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::assets::equipment::EquipmentResponse;
use crate::dtos::v1::operations::breweries::{
    BreweryFilterQuery, BreweryResponse, CreateBreweryRequest, UpdateBreweryRequest,
};
use crate::dtos::v1::operations::departments::DepartmentResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    breweries, departments, equipment,
    prelude::{Breweries, Departments, Equipment},
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::assets::equipment as equip_service;
use crate::services::v1::operations::departments as dept_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, breweries::Column)] = &[
    ("id", breweries::Column::Id),
    ("name", breweries::Column::Name),
    ("city", breweries::Column::City),
    ("state", breweries::Column::State),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &BreweryFilterQuery,
) -> AppResult<PaginatedResponse<BreweryResponse>> {
    let conn = db::pool();
    let mut select = Breweries::find();
    if let Some(city) = filter.city.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(breweries::Column::City.eq(city));
    }
    if let Some(state) = filter.state.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(breweries::Column::State.eq(state));
    }
    paginate_select(select, query, breweries::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateBreweryRequest) -> AppResult<BreweryResponse> {
    payload.validate()?;
    let active = breweries::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        address: Set(payload.address.trim().to_owned()),
        city: Set(payload.city.trim().to_owned()),
        state: Set(payload.state.trim().to_owned()),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<BreweryResponse> {
    Ok(find_or_404::<Breweries>(id, "Brewery", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateBreweryRequest) -> AppResult<BreweryResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Breweries>(id, "Brewery", conn).await?;
    let mut active: breweries::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(address) = payload.address {
        active.address = Set(address.trim().to_owned());
    }
    if let Some(city) = payload.city {
        active.city = Set(city.trim().to_owned());
    }
    if let Some(state) = payload.state {
        active.state = Set(state.trim().to_owned());
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Breweries>(id, "Brewery", db::pool()).await
}

pub async fn list_departments(
    brewery_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<DepartmentResponse>> {
    let conn = db::pool();
    find_or_404::<Breweries>(brewery_id, "Brewery", conn).await?;
    let select = Departments::find().filter(departments::Column::BreweryId.eq(brewery_id));
    paginate_select(
        select,
        query,
        departments::Column::Id,
        Order::Asc,
        dept_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_equipment(
    brewery_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<EquipmentResponse>> {
    let conn = db::pool();
    find_or_404::<Breweries>(brewery_id, "Brewery", conn).await?;
    let select = Equipment::find().filter(equipment::Column::BreweryId.eq(brewery_id));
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
