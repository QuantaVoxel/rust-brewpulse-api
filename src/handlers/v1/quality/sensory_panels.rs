use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::v1::quality::sensory_panels::{
    CreateSensoryPanelRequest, SensoryPanelFilterQuery, SensoryPanelResponse,
    UpdateSensoryPanelRequest,
};
use crate::dtos::v1::quality::sensory_results::SensoryResultResponse;
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::services::v1::quality::sensory_panels as service;
use crate::{empty_ok, json_ok, EmptyResult, JsonResult};

#[endpoint(tags("sensory-panels"))]
pub async fn list_sensory_panels(
    query: PaginationQuery,
    filter: SensoryPanelFilterQuery,
) -> JsonResult<PaginatedResponse<SensoryPanelResponse>> {
    json_ok(service::list(&query, &filter).await?)
}

#[endpoint(tags("sensory-panels"), status_codes(201, 400, 401, 409))]
pub async fn create_sensory_panel(
    payload: JsonBody<CreateSensoryPanelRequest>,
    res: &mut Response,
) -> JsonResult<SensoryPanelResponse> {
    let created = service::create(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("sensory-panels"))]
pub async fn get_sensory_panel(id: PathParam<i32>) -> JsonResult<SensoryPanelResponse> {
    json_ok(service::get(id.into_inner()).await?)
}

#[endpoint(tags("sensory-panels"))]
pub async fn update_sensory_panel(
    id: PathParam<i32>,
    payload: JsonBody<UpdateSensoryPanelRequest>,
) -> JsonResult<SensoryPanelResponse> {
    json_ok(service::update(id.into_inner(), payload.into_inner()).await?)
}

#[endpoint(tags("sensory-panels"))]
pub async fn delete_sensory_panel(id: PathParam<i32>) -> EmptyResult {
    service::delete(id.into_inner()).await?;
    empty_ok()
}

#[endpoint(tags("sensory-panels"))]
pub async fn list_sensory_panel_results(
    id: PathParam<i32>,
    query: PaginationQuery,
) -> JsonResult<PaginatedResponse<SensoryResultResponse>> {
    json_ok(service::list_sensory_results(id.into_inner(), &query).await?)
}
