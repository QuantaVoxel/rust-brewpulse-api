use std::str::FromStr;

use salvo::http::StatusError;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use validator::Validate;

use crate::dtos::auth::{ChangePasswordRequest, LoginInData, LoginOutData, UserRole};
use crate::dtos::users::SafeUser;
use crate::entities::{prelude::Users, users};
use crate::hoops::jwt;
use crate::{db, utils, AppError, AppResult};

pub async fn login(idata: LoginInData) -> AppResult<LoginOutData> {
    let conn = db::pool();
    let Some(user) = Users::find()
        .filter(users::Column::Username.eq(idata.username))
        .one(conn)
        .await?
    else {
        return Err(StatusError::unauthorized()
            .brief("User does not exist.")
            .into());
    };

    if utils::verify_password(&idata.password, &user.password).is_err() {
        return Err(StatusError::unauthorized()
            .brief("Account not exist or password is incorrect.")
            .into());
    }

    if !user.is_active {
        return Err(StatusError::forbidden()
            .brief("Account is inactive.")
            .into());
    }

    let role = UserRole::from_str(&user.role).map_err(AppError::internal)?;
    let (token, exp) = jwt::get_token(&user.id, role)?;
    Ok(LoginOutData {
        id: user.id,
        username: user.username,
        role,
        is_active: user.is_active,
        employee_id: user.employee_id,
        token,
        exp,
    })
}

pub async fn me(uid: &str) -> AppResult<SafeUser> {
    let conn = db::pool();
    let Some(user) = Users::find_by_id(uid).one(conn).await? else {
        return Err(StatusError::unauthorized()
            .brief("User no longer exists.")
            .into());
    };
    if !user.is_active {
        return Err(StatusError::forbidden()
            .brief("Account is inactive.")
            .into());
    }
    Ok(user.into())
}

pub async fn change_password(uid: &str, payload: ChangePasswordRequest) -> AppResult<()> {
    payload.validate()?;
    let conn = db::pool();
    let Some(user) = Users::find_by_id(uid).one(conn).await? else {
        return Err(StatusError::unauthorized()
            .brief("User no longer exists.")
            .into());
    };
    if !user.is_active {
        return Err(StatusError::forbidden()
            .brief("Account is inactive.")
            .into());
    }
    if utils::verify_password(&payload.current_password, &user.password).is_err() {
        return Err(StatusError::unauthorized()
            .brief("Current password is incorrect.")
            .into());
    }

    let mut active: users::ActiveModel = user.into();
    active.password = Set(utils::hash_password(&payload.new_password)?);
    active.update(conn).await?;
    Ok(())
}
