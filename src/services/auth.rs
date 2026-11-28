use salvo::http::StatusError;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::dtos::auth::{LoginInData, LoginOutData};
use crate::entities::users::Model;
use crate::entities::{prelude::Users, users};
use crate::hoops::jwt;
use crate::{db, utils, AppResult};

pub async fn login(idata: LoginInData) -> AppResult<LoginOutData> {
    let conn = db::pool();
    let Some(Model {
        id,
        username,
        password,
    }) = Users::find()
        .filter(users::Column::Username.eq(idata.username))
        .one(conn)
        .await?
    else {
        return Err(StatusError::unauthorized()
            .brief("User does not exist.")
            .into());
    };

    if utils::verify_password(&idata.password, &password).is_err() {
        return Err(StatusError::unauthorized()
            .brief("Account not exist or password is incorrect.")
            .into());
    }

    let (token, exp) = jwt::get_token(&id)?;
    Ok(LoginOutData {
        id,
        username,
        token,
        exp,
    })
}
