use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QuerySelect, Set,
};
use ulid::Ulid;
use validator::Validate;

use crate::dtos::users::{
    CreateUserRequest, SafeUser, UpdateUserRequest, UserListQuery, UserListResponse,
};
use crate::entities::{prelude::Users, users};
use crate::{db, utils, AppError, AppResult};

pub async fn create_user(payload: CreateUserRequest) -> AppResult<SafeUser> {
    payload.validate()?;
    let id = Ulid::new().to_string();
    let password = utils::hash_password(&payload.password)?;
    let conn = db::pool();
    let model = users::ActiveModel {
        id: Set(id.clone()),
        username: Set(payload.username.clone()),
        password: Set(password),
    };
    Users::insert(model).exec(conn).await?;

    Ok(SafeUser {
        id,
        username: payload.username,
    })
}

pub async fn update_user(user_id: String, payload: UpdateUserRequest) -> AppResult<SafeUser> {
    payload.validate()?;
    let conn = db::pool();
    let Some(user) = Users::find_by_id(&user_id).one(conn).await? else {
        return Err(AppError::not_found(format!("User {user_id} does not exist.")));
    };
    let mut active: users::ActiveModel = user.into();
    active.username = Set(payload.username);
    active.password = Set(utils::hash_password(&payload.password)?);

    let updated: users::Model = active.update(conn).await?;
    Ok(updated.into())
}

pub async fn delete_user(user_id: String) -> AppResult<()> {
    let conn = db::pool();
    let res = Users::delete_by_id(&user_id).exec(conn).await?;
    if res.rows_affected == 0 {
        return Err(AppError::not_found(format!("User {user_id} does not exist.")));
    }
    Ok(())
}

pub async fn list_users(query: UserListQuery) -> AppResult<UserListResponse> {
    let conn = db::pool();
    let mut select = Users::find();

    if let Some(username) = query.username.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        select = select.filter(users::Column::Username.contains(username));
    }

    let total = select.clone().count(conn).await?;
    let current_page = query.current_page.max(1);
    let page_size = query.page_size.clamp(1, 100);

    let data = select
        .offset((current_page - 1) * page_size)
        .limit(page_size)
        .all(conn)
        .await?
        .into_iter()
        .map(SafeUser::from)
        .collect::<Vec<_>>();

    Ok(UserListResponse {
        data,
        total,
        current_page,
        page_size,
    })
}
