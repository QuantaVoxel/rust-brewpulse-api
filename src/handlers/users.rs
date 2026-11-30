use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::users::{
    CreateUserRequest, SafeUser, UpdateUserRequest, UserListQuery, UserListResponse,
};
use crate::{empty_ok, hoops, json_ok, services, EmptyResult, JsonResult};

#[endpoint(tags("users"))]
pub async fn create_user(idata: JsonBody<CreateUserRequest>) -> JsonResult<SafeUser> {
    json_ok(services::users::create_user(idata.into_inner()).await?)
}

#[endpoint(tags("users"), parameters(("user_id", description = "user id")))]
pub async fn update_user(
    depot: &mut Depot,
    user_id: PathParam<String>,
    idata: JsonBody<UpdateUserRequest>,
) -> JsonResult<SafeUser> {
    let actor_uid = hoops::current_claims(depot)?.uid.clone();
    json_ok(
        services::users::update_user(user_id.into_inner(), idata.into_inner(), Some(&actor_uid))
            .await?,
    )
}

#[endpoint(tags("users"))]
pub async fn delete_user(depot: &mut Depot, user_id: PathParam<String>) -> EmptyResult {
    let actor_uid = hoops::current_claims(depot)?.uid.clone();
    services::users::delete_user(user_id.into_inner(), Some(&actor_uid)).await?;
    empty_ok()
}

#[endpoint(tags("users"))]
pub async fn list_users(query: UserListQuery) -> JsonResult<UserListResponse> {
    json_ok(services::users::list_users(query).await?)
}
