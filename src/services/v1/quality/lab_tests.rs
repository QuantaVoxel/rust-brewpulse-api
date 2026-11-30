use rust_decimal::Decimal;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::quality::lab_tests::{
    CreateLabTestRequest, LabTestFilterQuery, LabTestResponse, UpdateLabTestRequest,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    lab_tests,
    prelude::{LabTests, QualityParameters},
    quality_parameters,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, lab_tests::Column)] = &[
    ("id", lab_tests::Column::Id),
    ("batch_id", lab_tests::Column::BatchId),
    ("parameter_id", lab_tests::Column::ParameterId),
    ("tester_id", lab_tests::Column::TesterId),
    ("test_date", lab_tests::Column::TestDate),
    ("measured_value", lab_tests::Column::MeasuredValue),
    ("passed", lab_tests::Column::Passed),
];

/// Evaluates whether `measured_value` falls within `[min_acceptable, max_acceptable]`.
/// If `explicit_passed` is provided and contradicts the threshold evaluation, returns `400 Bad Request`.
pub fn evaluate_lab_test_passed(
    measured_value: Decimal,
    param: &quality_parameters::Model,
    explicit_passed: Option<bool>,
) -> AppResult<bool> {
    let within_bounds =
        measured_value >= param.min_acceptable && measured_value <= param.max_acceptable;
    if let Some(explicit) = explicit_passed
        && explicit != within_bounds
    {
        return Err(AppError::bad_request(format!(
            "passed={explicit} contradicts quality parameter '{}' bounds [{}, {}] for measured_value={measured_value}",
            param.name, param.min_acceptable, param.max_acceptable
        )));
    }
    Ok(within_bounds)
}

pub async fn list(
    query: &PaginationQuery,
    filter: &LabTestFilterQuery,
) -> AppResult<PaginatedResponse<LabTestResponse>> {
    let conn = db::pool();
    let mut select = LabTests::find();
    if let Some(batch_id) = filter.batch_id {
        select = select.filter(lab_tests::Column::BatchId.eq(batch_id));
    }
    if let Some(parameter_id) = filter.parameter_id {
        select = select.filter(lab_tests::Column::ParameterId.eq(parameter_id));
    }
    if let Some(tester_id) = filter.tester_id {
        select = select.filter(lab_tests::Column::TesterId.eq(tester_id));
    }
    if let Some(passed) = filter.passed {
        select = select.filter(lab_tests::Column::Passed.eq(passed));
    }
    paginate_select(select, query, lab_tests::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateLabTestRequest) -> AppResult<LabTestResponse> {
    payload.validate()?;
    let conn = db::pool();
    let param =
        find_or_404::<QualityParameters>(payload.parameter_id, "QualityParameter", conn).await?;
    let passed = evaluate_lab_test_passed(payload.measured_value, &param, payload.passed)?;

    let active = lab_tests::ActiveModel {
        batch_id: Set(payload.batch_id),
        parameter_id: Set(payload.parameter_id),
        tester_id: Set(payload.tester_id),
        test_date: Set(payload.test_date),
        measured_value: Set(payload.measured_value),
        passed: Set(passed),
        ..Default::default()
    };
    Ok(active.insert(conn).await?.into())
}

pub async fn get(id: i32) -> AppResult<LabTestResponse> {
    Ok(find_or_404::<LabTests>(id, "LabTest", db::pool())
        .await?
        .into())
}

pub async fn update(id: i32, payload: UpdateLabTestRequest) -> AppResult<LabTestResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<LabTests>(id, "LabTest", conn).await?;
    let effective_parameter_id = payload.parameter_id.unwrap_or(existing.parameter_id);
    let effective_measured_value = payload.measured_value.unwrap_or(existing.measured_value);
    let param =
        find_or_404::<QualityParameters>(effective_parameter_id, "QualityParameter", conn).await?;
    let evaluated_passed =
        evaluate_lab_test_passed(effective_measured_value, &param, payload.passed)?;

    let mut active: lab_tests::ActiveModel = existing.into();
    if let Some(batch_id) = payload.batch_id {
        active.batch_id = Set(batch_id);
    }
    if let Some(parameter_id) = payload.parameter_id {
        active.parameter_id = Set(parameter_id);
    }
    if let Some(tester_id) = payload.tester_id {
        active.tester_id = Set(tester_id);
    }
    if let Some(test_date) = payload.test_date {
        active.test_date = Set(test_date);
    }
    if let Some(measured_value) = payload.measured_value {
        active.measured_value = Set(measured_value);
    }
    active.passed = Set(evaluated_passed);

    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<LabTests>(id, "LabTest", db::pool()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_evaluate_lab_test_passed() {
        let param = quality_parameters::Model {
            id: 1,
            name: "Final pH".to_owned(),
            min_acceptable: Decimal::from_str("4.1000").unwrap(),
            max_acceptable: Decimal::from_str("4.5000").unwrap(),
        };

        assert!(
            evaluate_lab_test_passed(Decimal::from_str("4.3000").unwrap(), &param, None).unwrap()
        );
        assert!(
            evaluate_lab_test_passed(Decimal::from_str("4.1000").unwrap(), &param, Some(true))
                .unwrap()
        );
        assert!(
            !evaluate_lab_test_passed(Decimal::from_str("4.8000").unwrap(), &param, None).unwrap()
        );
        assert!(
            !evaluate_lab_test_passed(Decimal::from_str("4.8000").unwrap(), &param, Some(false))
                .unwrap()
        );
        // Contradictions must fail with 400
        assert!(
            evaluate_lab_test_passed(Decimal::from_str("4.3000").unwrap(), &param, Some(false))
                .is_err()
        );
        assert!(
            evaluate_lab_test_passed(Decimal::from_str("4.8000").unwrap(), &param, Some(true))
                .is_err()
        );
    }
}
