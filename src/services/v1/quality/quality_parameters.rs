use rust_decimal::Decimal;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::quality::lab_tests::LabTestResponse;
use crate::dtos::v1::quality::quality_parameters::{
    CreateQualityParameterRequest, QualityParameterResponse, UpdateQualityParameterRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    lab_tests,
    prelude::{LabTests, QualityParameters},
    quality_parameters,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::quality::lab_tests as lab_test_service;
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, quality_parameters::Column)] = &[
    ("id", quality_parameters::Column::Id),
    ("name", quality_parameters::Column::Name),
    ("min_acceptable", quality_parameters::Column::MinAcceptable),
    ("max_acceptable", quality_parameters::Column::MaxAcceptable),
];

pub fn validate_bounds(min_acceptable: Decimal, max_acceptable: Decimal) -> AppResult<()> {
    if min_acceptable > max_acceptable {
        return Err(AppError::bad_request(
            "min_acceptable must be less than or equal to max_acceptable",
        ));
    }
    Ok(())
}

pub async fn list(query: &PaginationQuery) -> AppResult<PaginatedResponse<QualityParameterResponse>> {
    paginate_select(
        QualityParameters::find(),
        query,
        quality_parameters::Column::Id,
        Order::Asc,
        SORT_FIELDS,
        db::pool(),
    )
    .await
}

pub async fn create(
    payload: CreateQualityParameterRequest,
) -> AppResult<QualityParameterResponse> {
    payload.validate()?;
    validate_bounds(payload.min_acceptable, payload.max_acceptable)?;
    let active = quality_parameters::ActiveModel {
        name: Set(payload.name.trim().to_owned()),
        min_acceptable: Set(payload.min_acceptable),
        max_acceptable: Set(payload.max_acceptable),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<QualityParameterResponse> {
    Ok(
        find_or_404::<QualityParameters>(id, "QualityParameter", db::pool())
            .await?
            .into(),
    )
}

pub async fn update(
    id: i32,
    payload: UpdateQualityParameterRequest,
) -> AppResult<QualityParameterResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<QualityParameters>(id, "QualityParameter", conn).await?;
    let effective_min = payload.min_acceptable.unwrap_or(existing.min_acceptable);
    let effective_max = payload.max_acceptable.unwrap_or(existing.max_acceptable);
    validate_bounds(effective_min, effective_max)?;

    let mut active: quality_parameters::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active.name = Set(name.trim().to_owned());
    }
    if let Some(min_acceptable) = payload.min_acceptable {
        active.min_acceptable = Set(min_acceptable);
    }
    if let Some(max_acceptable) = payload.max_acceptable {
        active.max_acceptable = Set(max_acceptable);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<QualityParameters>(id, "QualityParameter", db::pool()).await
}

pub async fn list_lab_tests(
    parameter_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<LabTestResponse>> {
    let conn = db::pool();
    find_or_404::<QualityParameters>(parameter_id, "QualityParameter", conn).await?;
    let select = LabTests::find().filter(lab_tests::Column::ParameterId.eq(parameter_id));
    paginate_select(
        select,
        query,
        lab_tests::Column::Id,
        Order::Asc,
        lab_test_service::SORT_FIELDS,
        conn,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_quality_parameter_bounds_validation() {
        assert!(
            validate_bounds(
                Decimal::from_str("4.0000").unwrap(),
                Decimal::from_str("4.6000").unwrap()
            )
            .is_ok()
        );
        assert!(
            validate_bounds(
                Decimal::from_str("4.5000").unwrap(),
                Decimal::from_str("4.5000").unwrap()
            )
            .is_ok()
        );
        assert!(
            validate_bounds(
                Decimal::from_str("5.0000").unwrap(),
                Decimal::from_str("4.0000").unwrap()
            )
            .is_err()
        );
    }
}
