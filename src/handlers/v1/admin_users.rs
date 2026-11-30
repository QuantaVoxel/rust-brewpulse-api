use salvo::http::StatusCode;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::users::{
    AdminUpdateUserRequest, AdminUserFilterQuery, CreateUserRequest, SafeUser,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::{empty_ok, hoops, json_ok, services, EmptyResult, JsonResult};

#[endpoint(tags("admin-users"))]
pub async fn list_admin_users(
    query: PaginationQuery,
    filter: AdminUserFilterQuery,
) -> JsonResult<PaginatedResponse<SafeUser>> {
    json_ok(services::users::admin_list_users(&query, &filter).await?)
}

#[endpoint(tags("admin-users"), status_codes(201, 400, 401, 403, 409))]
pub async fn create_admin_user(
    payload: JsonBody<CreateUserRequest>,
    res: &mut Response,
) -> JsonResult<SafeUser> {
    let created = services::users::create_user(payload.into_inner()).await?;
    res.status_code(StatusCode::CREATED);
    json_ok(created)
}

#[endpoint(tags("admin-users"))]
pub async fn get_admin_user(user_id: PathParam<String>) -> JsonResult<SafeUser> {
    json_ok(services::users::admin_get_user(&user_id.into_inner()).await?)
}

#[endpoint(tags("admin-users"))]
pub async fn update_admin_user(
    depot: &mut Depot,
    user_id: PathParam<String>,
    payload: JsonBody<AdminUpdateUserRequest>,
) -> JsonResult<SafeUser> {
    let actor_uid = hoops::current_claims(depot)?.uid.clone();
    json_ok(
        services::users::admin_update_user(
            &user_id.into_inner(),
            payload.into_inner(),
            Some(&actor_uid),
        )
        .await?,
    )
}

#[endpoint(tags("admin-users"))]
pub async fn delete_admin_user(depot: &mut Depot, user_id: PathParam<String>) -> EmptyResult {
    let actor_uid = hoops::current_claims(depot)?.uid.clone();
    services::users::delete_user(user_id.into_inner(), Some(&actor_uid)).await?;
    empty_ok()
}
