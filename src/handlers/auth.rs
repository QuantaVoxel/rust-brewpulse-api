use cookie::Cookie;
use salvo::oapi::extract::*;
use salvo::prelude::*;

use crate::dtos::auth::{LoginInData, LoginOutData};
use crate::services;
use crate::{json_ok, JsonResult};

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
