use rust_decimal::Decimal;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::quality::sensory_panels::{
    CreateSensoryPanelRequest, SensoryPanelFilterQuery, SensoryPanelResponse,
    UpdateSensoryPanelRequest,
};
use crate::dtos::v1::quality::sensory_results::SensoryResultResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    prelude::{SensoryPanels, SensoryResults},
    sensory_panels, sensory_results,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::quality::sensory_results as sensory_result_service;
use crate::{db, AppResult};

pub const SORT_FIELDS: &[(&str, sensory_panels::Column)] = &[
    ("id", sensory_panels::Column::Id),
    ("batch_id", sensory_panels::Column::BatchId),
    ("panel_date", sensory_panels::Column::PanelDate),
    ("overall_rating", sensory_panels::Column::OverallRating),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &SensoryPanelFilterQuery,
) -> AppResult<PaginatedResponse<SensoryPanelResponse>> {
    let conn = db::pool();
    let mut select = SensoryPanels::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(sensory_panels::Column::BatchId.eq(batch_id));
    }
    paginate_select(
        select,
        query,
        sensory_panels::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateSensoryPanelRequest) -> AppResult<SensoryPanelResponse> {
    payload.validate()?;
    let active = sensory_panels::ActiveModel {
        batch_id: Set(payload.batch_id),
        panel_date: Set(payload.panel_date),
        overall_rating: Set(payload.overall_rating.unwrap_or(Decimal::ZERO)),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<SensoryPanelResponse> {
    Ok(
        find_or_404::<SensoryPanels>(id, "SensoryPanel", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateSensoryPanelRequest,
) -> AppResult<SensoryPanelResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<SensoryPanels>(id, "SensoryPanel", conn).await?;
    let mut active: sensory_panels::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(panel_date) = payload.panel_date {
        active.panel_date = Set(panel_date);
    }
    if let Some(overall_rating) = payload.overall_rating {
        active.overall_rating = Set(overall_rating);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<SensoryPanels>(id, "SensoryPanel", db::pool()).await
}

pub async fn list_sensory_results(
    panel_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SensoryResultResponse>> {
    let conn = db::pool();
    find_or_404::<SensoryPanels>(panel_id, "SensoryPanel", conn).await?;
    let select = SensoryResults::find().filter(sensory_results::Column::PanelId.eq(panel_id));
    paginate_select(
        select,
        query,
        sensory_results::Column::Id,
        Order::Asc,
        sensory_result_service::SORT_FIELDS,
        conn,
    )
    .await
}
