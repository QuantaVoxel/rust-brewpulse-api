use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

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
use crate::dtos::v1::traceability::{BatchAuditResponse, BatchTraceResponse};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::production::batches as service;
use crate::services::v1::traceability as trace_service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("batches"))]
pub async fn list_batches(
    query: PaginationQuery,
    filter: BatchFilterQuery,
) -> JsonResult<PaginatedResponse<BatchResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("batches"), status_codes(201, 400, 401, 409))]
pub async fn create_batch(
    payload: JsonBody<CreateBatchRequest>,
    res: &mut Response,
) -> JsonResult<BatchResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("batches"))]
pub async fn get_batch(id: PathParam<i32>) -> JsonResult<BatchResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("batches"))]
pub async fn update_batch(
    id: PathParam<i32>,
    payload: JsonBody<UpdateBatchRequest>,
) -> JsonResult<BatchResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("batches"))]
pub async fn delete_batch(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("batches"))]
pub async fn list_batch_brewhouse_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<BrewhouseLogResponse>> {
    json_ok(service::list_brewhouse_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_fermentation_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<FermentationLogResponse>> {
    json_ok(service::list_fermentation_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_dry_hopping_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<DryHoppingLogResponse>> {
    json_ok(service::list_dry_hopping_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_bright_tank_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<BrightTankLogResponse>> {
    json_ok(service::list_bright_tank_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_waste_logs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<WasteLogResponse>> {
    json_ok(service::list_waste_logs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_lab_tests(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<LabTestResponse>> {
    json_ok(service::list_lab_tests(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_sensory_panels(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SensoryPanelResponse>> {
    json_ok(service::list_sensory_panels(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn list_batch_packaging_runs(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<PackagingRunResponse>> {
    json_ok(service::list_packaging_runs(id.into_inner(), &query).await?)
}

#[endpoint(tags("batches"))]
pub async fn trace_batch(id: PathParam<i32>) -> JsonResult<BatchTraceResponse> {
    json_ok(trace_service::get_batch_trace(id.into_inner()).await?)
}

#[endpoint(tags("batches"))]
pub async fn audit_batch(id: PathParam<i32>) -> JsonResult<BatchAuditResponse> {
    json_ok(trace_service::get_batch_audit(id.into_inner()).await?)
}
