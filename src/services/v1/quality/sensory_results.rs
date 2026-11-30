use rust_decimal::Decimal;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseTransaction, EntityTrait, Order, QueryFilter, Set,
    TransactionTrait,
};
use validator::Validate;

use crate::dtos::v1::quality::sensory_results::{
    CreateSensoryResultRequest, SensoryResultFilterQuery, SensoryResultResponse,
    UpdateSensoryResultRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    prelude::{SensoryPanels, SensoryResults},
    sensory_panels, sensory_results,
};
use crate::services::common::{find_or_404, paginate_select};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, sensory_results::Column)] = &[
    ("id", sensory_results::Column::Id),
    ("panel_id", sensory_results::Column::PanelId),
    ("employee_id", sensory_results::Column::EmployeeId),
    ("score", sensory_results::Column::Score),
    ("aroma_score", sensory_results::Column::AromaScore),
    ("flavor_score", sensory_results::Column::FlavorScore),
    ("appearance_score", sensory_results::Column::AppearanceScore),
];

/// Computes the arithmetic mean of `scores` rounded to 1 decimal place (`0.0` if empty),
/// clamped to `99.9` to fit `sensory_panels.overall_rating` `DECIMAL(3,1)`.
pub fn compute_overall_rating(scores: &[i32]) -> Decimal {
    if scores.is_empty() {
        return Decimal::ZERO;
    }
    let sum: i64 = scores.iter().map(|&s| i64::from(s)).sum();
    let count = i64::try_from(scores.len()).unwrap_or(i64::MAX);
    let mean = (Decimal::from(sum) / Decimal::from(count)).round_dp(1);
    mean.min(Decimal::new(999, 1))
}

async fn recalculate_panel_rating(panel_id: i32, txn: &DatabaseTransaction) -> AppResult<()> {
    let panel = SensoryPanels::find_by_id(panel_id)
        .one(txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SensoryPanel {panel_id} not found")))?;
    let results = SensoryResults::find()
        .filter(sensory_results::Column::PanelId.eq(panel_id))
        .all(txn)
        .await?;
    let scores: Vec<i32> = results.into_iter().map(|r| r.score).collect();
    let new_rating = compute_overall_rating(&scores);

    let mut panel_active: sensory_panels::ActiveModel = panel.into();
    panel_active.overall_rating = Set(new_rating);
    panel_active.update(txn).await?;
    Ok(())
}

pub async fn list(
    query: &PaginationQuery,
    filter: &SensoryResultFilterQuery,
) -> AppResult<PaginatedResponse<SensoryResultResponse>> {
    let conn = db::pool();
    let mut select = SensoryResults::find();
    if let Some(panel_id) = filter.panel_id {
        select = select.filter(sensory_results::Column::PanelId.eq(panel_id));
    }
    if let Some(employee_id) = filter.employee_id {
        select = select.filter(sensory_results::Column::EmployeeId.eq(employee_id));
    }
    paginate_select(
        select,
        query,
        sensory_results::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn create(payload: CreateSensoryResultRequest) -> AppResult<SensoryResultResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;
    let panel_id = payload.panel_id;
    let active = sensory_results::ActiveModel {
        panel_id: Set(panel_id),
        employee_id: Set(payload.employee_id),
        score: Set(payload.score),
        aroma_score: Set(payload.aroma_score),
        flavor_score: Set(payload.flavor_score),
        appearance_score: Set(payload.appearance_score),
        notes: Set(payload.notes.trim().to_owned()),
        ..Default::default()
    };
    let created = active.insert(&txn).await?;
    recalculate_panel_rating(panel_id, &txn).await?;
    txn.commit().await?;
    Ok(created.into())
}

pub async fn get(id: i32) -> AppResult<SensoryResultResponse> {
    Ok(
        find_or_404::<SensoryResults>(id, "SensoryResult", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateSensoryResultRequest,
) -> AppResult<SensoryResultResponse> {
    payload.validate()?;
    let txn = db::pool().begin().await?;
    let existing = SensoryResults::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SensoryResult {id} not found")))?;
    let old_panel_id = existing.panel_id;

    let mut active: sensory_results::ActiveModel = existing.into();
    if let Some(panel_id) = payload.panel_id {
        active.panel_id = Set(panel_id);
    }
    if let Some(employee_id) = payload.employee_id {
        active.employee_id = Set(employee_id);
    }
    if let Some(score) = payload.score {
        active.score = Set(score);
    }
    if let Some(aroma_score) = payload.aroma_score {
        active.aroma_score = Set(aroma_score);
    }
    if let Some(flavor_score) = payload.flavor_score {
        active.flavor_score = Set(flavor_score);
    }
    if let Some(appearance_score) = payload.appearance_score {
        active.appearance_score = Set(appearance_score);
    }
    if let Some(notes) = payload.notes {
        active.notes = Set(notes.trim().to_owned());
    }
    let updated = active.update(&txn).await?;
    let new_panel_id = updated.panel_id;

    recalculate_panel_rating(new_panel_id, &txn).await?;
    if old_panel_id != new_panel_id {
        recalculate_panel_rating(old_panel_id, &txn).await?;
    }
    txn.commit().await?;
    Ok(updated.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    let txn = db::pool().begin().await?;
    let existing = SensoryResults::find_by_id(id)
        .one(&txn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("SensoryResult {id} not found")))?;
    let panel_id = existing.panel_id;
    SensoryResults::delete_by_id(id).exec(&txn).await?;
    recalculate_panel_rating(panel_id, &txn).await?;
    txn.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_compute_overall_rating() {
        assert_eq!(compute_overall_rating(&[]), Decimal::ZERO);
        assert_eq!(
            compute_overall_rating(&[80, 85, 86]),
            Decimal::from_str("83.7").unwrap()
        );
        assert_eq!(
            compute_overall_rating(&[100, 100]),
            Decimal::from_str("99.9").unwrap()
        );
    }
}
