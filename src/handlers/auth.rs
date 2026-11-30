use cookie::Cookie;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::auth::{ChangePasswordRequest, LoginInData, LoginOutData};
use crate::dtos::users::SafeUser;
use crate::{empty_ok, hoops, json_ok, services, EmptyResult, JsonResult};

#[endpoint(tags("auth"))]
pub async fn post_login(
    idata: JsonBody<LoginInData>,
    res: &mut Response,
) -> JsonResult<LoginOutData> {
    let odata = services::auth::login(idata.into_inner()).await?;
    let cookie = Cookie::build(("jwt_token", odata.token.clone()))
        .path("/")
        .http_only(true)
        .build();
    res.add_cookie(cookie);
    json_ok(odata)
}

#[endpoint(tags("auth"))]
pub async fn get_me(depot: &mut Depot) -> JsonResult<SafeUser> {
    let uid = hoops::current_claims(depot)?.uid.clone();
    json_ok(services::auth::me(&uid).await?)
}

#[endpoint(tags("auth"))]
pub async fn post_change_password(
    depot: &mut Depot,
    payload: JsonBody<ChangePasswordRequest>,
) -> EmptyResult {
    let uid = hoops::current_claims(depot)?.uid.clone();
    services::auth::change_password(&uid, payload.into_inner()).await?;
    empty_ok()
}
