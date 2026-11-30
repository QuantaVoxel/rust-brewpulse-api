use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Order, QueryFilter, Set};
use validator::Validate;

use crate::dtos::v1::packaging::PackagingRunResponse;
use crate::dtos::v1::production::batches::{
    BatchFilterQuery, BatchResponse, CreateBatchRequest, UpdateBatchRequest,
};
use crate::dtos::v1::production::brewhouse_logs::BrewhouseLogResponse;
use crate::dtos::v1::production::bright_tank_logs::BrightTankLogResponse;
use crate::dtos::v1::production::dry_hopping_logs::DryHoppingLogResponse;
use crate::dtos::v1::production::fermentation_logs::FermentationLogResponse;
use crate::dtos::v1::production::waste_logs::WasteLogResponse;
use crate::dtos::v1::quality::{LabTestResponse, SensoryPanelResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{
    batches, brewhouse_logs, bright_tank_logs, dry_hopping_logs, fermentation_logs, lab_tests,
    packaging_runs,
    prelude::{
        Batches, BrewhouseLogs, BrightTankLogs, DryHoppingLogs, FermentationLogs, LabTests,
        PackagingRuns, SensoryPanels, WasteLogs,
    },
    sensory_panels, waste_logs,
};
use crate::services::common::{delete_or_404, find_or_404, paginate_select};
use crate::services::v1::production::{
    brewhouse_logs as brewhouse_service, bright_tank_logs as bright_tank_service,
    dry_hopping_logs as dry_hopping_service, fermentation_logs as fermentation_service,
    waste_logs as waste_service,
};
use crate::{db, AppError, AppResult};

pub const SORT_FIELDS: &[(&str, batches::Column)] = &[
    ("id", batches::Column::Id),
    ("recipe_id", batches::Column::RecipeId),
    ("yeast_generation_id", batches::Column::YeastGenerationId),
    ("brew_date", batches::Column::BrewDate),
    ("volume_gallons", batches::Column::VolumeGallons),
];

const LAB_TEST_SORT_FIELDS: &[(&str, lab_tests::Column)] = &[
    ("id", lab_tests::Column::Id),
    ("batch_id", lab_tests::Column::BatchId),
    ("parameter_id", lab_tests::Column::ParameterId),
    ("tester_id", lab_tests::Column::TesterId),
    ("test_date", lab_tests::Column::TestDate),
    ("measured_value", lab_tests::Column::MeasuredValue),
    ("passed", lab_tests::Column::Passed),
];

const SENSORY_PANEL_SORT_FIELDS: &[(&str, sensory_panels::Column)] = &[
    ("id", sensory_panels::Column::Id),
    ("batch_id", sensory_panels::Column::BatchId),
    ("panel_date", sensory_panels::Column::PanelDate),
    ("overall_rating", sensory_panels::Column::OverallRating),
];

const PACKAGING_RUN_SORT_FIELDS: &[(&str, packaging_runs::Column)] = &[
    ("id", packaging_runs::Column::Id),
    ("batch_id", packaging_runs::Column::BatchId),
    ("packaging_type_id", packaging_runs::Column::PackagingTypeId),
    ("run_date", packaging_runs::Column::RunDate),
    ("quantity_packaged", packaging_runs::Column::QuantityPackaged),
];

pub async fn list(
    query: &PaginationQuery,
    filter: &BatchFilterQuery,
) -> AppResult<PaginatedResponse<BatchResponse>> {
    if let (Some(start), Some(end)) = (filter.start_date, filter.end_date)
        && start > end
    {
        return Err(AppError::bad_request(
            "start_date must be less than or equal to end_date",
        ));
    }

    let conn = db::pool();
    let mut select = Batches::find();
    if let Some(recipe_id) = filter.recipe_id {
        select = select.filter(batches::Column::RecipeId.eq(recipe_id));
    }
    if let Some(yeast_generation_id) = filter.yeast_generation_id {
        select = select.filter(batches::Column::YeastGenerationId.eq(yeast_generation_id));
    }
    if let Some(start_date) = filter.start_date {
        select = select.filter(batches::Column::BrewDate.gte(start_date));
    }
    if let Some(end_date) = filter.end_date {
        select = select.filter(batches::Column::BrewDate.lte(end_date));
    }

    paginate_select(select, query, batches::Column::Id, Order::Asc, SORT_FIELDS, conn).await
}

pub async fn create(payload: CreateBatchRequest) -> AppResult<BatchResponse> {
    payload.validate()?;
    let active = batches::ActiveModel {
        recipe_id: Set(payload.recipe_id),
        yeast_generation_id: Set(payload.yeast_generation_id),
        brew_date: Set(payload.brew_date),
        volume_gallons: Set(payload.volume_gallons),
        ..Default::default()
    };
    Ok(active.insert(db::pool()).await?.into())
}

pub async fn get(id: i32) -> AppResult<BatchResponse> {
    Ok(find_or_404::<Batches>(id, "Batch", db::pool()).await?.into())
}

pub async fn update(id: i32, payload: UpdateBatchRequest) -> AppResult<BatchResponse> {
    payload.validate()?;
    let conn = db::pool();
    let existing = find_or_404::<Batches>(id, "Batch", conn).await?;
    let mut active: batches::ActiveModel = existing.into();
    if let Some(recipe_id) = payload.recipe_id {
        active.recipe_id = Set(recipe_id);
    }
    if let Some(yeast_generation_id) = payload.yeast_generation_id {
        active.yeast_generation_id = Set(yeast_generation_id);
    }
    if let Some(brew_date) = payload.brew_date {
        active.brew_date = Set(brew_date);
    }
    if let Some(volume_gallons) = payload.volume_gallons {
        active.volume_gallons = Set(volume_gallons);
    }
    Ok(active.update(conn).await?.into())
}

pub async fn delete(id: i32) -> AppResult<()> {
    delete_or_404::<Batches>(id, "Batch", db::pool()).await
}

pub async fn list_brewhouse_logs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<BrewhouseLogResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = BrewhouseLogs::find().filter(brewhouse_logs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        brewhouse_logs::Column::Id,
        Order::Asc,
        brewhouse_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_fermentation_logs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<FermentationLogResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select =
        FermentationLogs::find().filter(fermentation_logs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        fermentation_logs::Column::Id,
        Order::Asc,
        fermentation_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_dry_hopping_logs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<DryHoppingLogResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = DryHoppingLogs::find().filter(dry_hopping_logs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        dry_hopping_logs::Column::Id,
        Order::Asc,
        dry_hopping_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_bright_tank_logs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<BrightTankLogResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = BrightTankLogs::find().filter(bright_tank_logs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        bright_tank_logs::Column::Id,
        Order::Asc,
        bright_tank_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_waste_logs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<WasteLogResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = WasteLogs::find().filter(waste_logs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        waste_logs::Column::Id,
        Order::Asc,
        waste_service::SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_lab_tests(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<LabTestResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = LabTests::find().filter(lab_tests::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        lab_tests::Column::Id,
        Order::Asc,
        LAB_TEST_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_sensory_panels(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<SensoryPanelResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = SensoryPanels::find().filter(sensory_panels::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        sensory_panels::Column::Id,
        Order::Asc,
        SENSORY_PANEL_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn list_packaging_runs(
    batch_id: i32,
    query: &PaginationQuery,
) -> AppResult<PaginatedResponse<PackagingRunResponse>> {
    let conn = db::pool();
    find_or_404::<Batches>(batch_id, "Batch", conn).await?;
    let select = PackagingRuns::find().filter(packaging_runs::Column::BatchId.eq(batch_id));
    paginate_select(
        select,
        query,
        packaging_runs::Column::Id,
        Order::Asc,
        PACKAGING_RUN_SORT_FIELDS,
        conn,
    )
    .await
}
