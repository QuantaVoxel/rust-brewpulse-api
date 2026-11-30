use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, Order, PaginatorTrait,
    QueryFilter, QuerySelect, Set,
};
use ulid::Ulid;
use validator::Validate;

use crate::dtos::auth::UserRole;
use crate::dtos::users::{
    AdminUpdateUserRequest, AdminUserFilterQuery, CreateUserRequest, SafeUser, UpdateUserRequest,
    UserListQuery, UserListResponse,
};
use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::entities::{prelude::Users, users};
use crate::services::common::paginate_select;
use crate::{db, utils, AppError, AppResult};

pub const ADMIN_USER_SORT_FIELDS: &[(&str, users::Column)] = &[
    ("id", users::Column::Id),
    ("username", users::Column::Username),
    ("role", users::Column::Role),
    ("is_active", users::Column::IsActive),
    ("employee_id", users::Column::EmployeeId),
];

async fn ensure_not_last_active_admin(
    target_id: &str,
    conn: &DatabaseConnection,
) -> AppResult<()> {
    let other_active_admins = Users::find()
        .filter(users::Column::Role.eq(UserRole::Admin.as_str()))
        .filter(users::Column::IsActive.eq(true))
        .filter(users::Column::Id.ne(target_id))
        .count(conn)
        .await?;
    if other_active_admins == 0 {
        return Err(AppError::conflict(
            "Cannot remove, demote, or deactivate the last active admin",
        ));
    }
    Ok(())
}

fn check_admin_mutation_guards(
    actor_uid: Option<&str>,
    target: &users::Model,
    new_role: UserRole,
    new_is_active: bool,
) -> AppResult<()> {
    if actor_uid == Some(target.id.as_str()) {
        if !new_is_active {
            return Err(AppError::bad_request(
                "Admins cannot deactivate their own account",
            ));
        }
        if new_role != UserRole::Admin {
            return Err(AppError::bad_request(
                "Admins cannot demote their own role",
            ));
        }
    }
    Ok(())
}

pub async fn create_user(payload: CreateUserRequest) -> AppResult<SafeUser> {
    payload.validate()?;
    let id = Ulid::new().to_string();
    let password = utils::hash_password(&payload.password)?;
    let role = payload.role.unwrap_or(UserRole::Employee);
    let is_active = payload.is_active.unwrap_or(true);
    let conn = db::pool();
    let model = users::ActiveModel {
        id: Set(id.clone()),
        username: Set(payload.username.trim().to_owned()),
        password: Set(password),
        role: Set(role.as_str().to_owned()),
        is_active: Set(is_active),
        employee_id: Set(payload.employee_id),
    };
    let inserted = model.insert(conn).await?;
    Ok(inserted.into())
}

pub async fn update_user(
    user_id: String,
    payload: UpdateUserRequest,
    actor_uid: Option<&str>,
) -> AppResult<SafeUser> {
    payload.validate()?;
    let conn = db::pool();
    let Some(user) = Users::find_by_id(&user_id).one(conn).await? else {
        return Err(AppError::not_found(format!(
            "User {user_id} does not exist."
        )));
    };

    let new_role = payload
        .role
        .unwrap_or_else(|| user.role.parse().unwrap_or(UserRole::Employee));
    let new_is_active = payload.is_active.unwrap_or(user.is_active);
    let was_active_admin = user.role == UserRole::Admin.as_str() && user.is_active;
    let stays_active_admin = new_role == UserRole::Admin && new_is_active;

    check_admin_mutation_guards(actor_uid, &user, new_role, new_is_active)?;
    if was_active_admin && !stays_active_admin {
        ensure_not_last_active_admin(&user.id, conn).await?;
    }

    let mut active: users::ActiveModel = user.into();
    active.username = Set(payload.username.trim().to_owned());
    active.password = Set(utils::hash_password(&payload.password)?);
    active.role = Set(new_role.as_str().to_owned());
    active.is_active = Set(new_is_active);
    if payload.employee_id.is_some() {
        active.employee_id = Set(payload.employee_id);
    }

    let updated: users::Model = active.update(conn).await?;
    Ok(updated.into())
}

pub async fn delete_user(user_id: String, actor_uid: Option<&str>) -> AppResult<()> {
    if actor_uid == Some(user_id.as_str()) {
        return Err(AppError::bad_request(
            "Admins cannot delete their own account",
        ));
    }
    let conn = db::pool();
    let Some(user) = Users::find_by_id(&user_id).one(conn).await? else {
        return Err(AppError::not_found(format!(
            "User {user_id} does not exist."
        )));
    };
    if user.role == UserRole::Admin.as_str() && user.is_active {
        ensure_not_last_active_admin(&user.id, conn).await?;
    }
    Users::delete_by_id(&user_id).exec(conn).await?;
    Ok(())
}

pub async fn list_users(query: UserListQuery) -> AppResult<UserListResponse> {
    let conn = db::pool();
    let mut select = Users::find();

    if let Some(username) = query
        .username
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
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

pub async fn admin_list_users(
    query: &PaginationQuery,
    filter: &AdminUserFilterQuery,
) -> AppResult<PaginatedResponse<SafeUser>> {
    let conn = db::pool();
    let mut select = Users::find();
    if let Some(username) = filter
        .username
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        select = select.filter(users::Column::Username.contains(username));
    }
    if let Some(role) = filter.role {
        select = select.filter(users::Column::Role.eq(role.as_str()));
    }
    if let Some(is_active) = filter.is_active {
        select = select.filter(users::Column::IsActive.eq(is_active));
    }
    paginate_select(
        select,
        query,
        users::Column::Username,
        Order::Asc,
        ADMIN_USER_SORT_FIELDS,
        conn,
    )
    .await
}

pub async fn admin_get_user(user_id: &str) -> AppResult<SafeUser> {
    let conn = db::pool();
    Users::find_by_id(user_id)
        .one(conn)
        .await?
        .map(SafeUser::from)
        .ok_or_else(|| AppError::not_found(format!("User {user_id} does not exist.")))
}

pub async fn admin_update_user(
    user_id: &str,
    payload: AdminUpdateUserRequest,
    actor_uid: Option<&str>,
) -> AppResult<SafeUser> {
    payload.validate()?;
    let conn = db::pool();
    let Some(user) = Users::find_by_id(user_id).one(conn).await? else {
        return Err(AppError::not_found(format!(
            "User {user_id} does not exist."
        )));
    };

    let new_role = payload
        .role
        .unwrap_or_else(|| user.role.parse().unwrap_or(UserRole::Employee));
    let new_is_active = payload.is_active.unwrap_or(user.is_active);
    let was_active_admin = user.role == UserRole::Admin.as_str() && user.is_active;
    let stays_active_admin = new_role == UserRole::Admin && new_is_active;

    check_admin_mutation_guards(actor_uid, &user, new_role, new_is_active)?;
    if was_active_admin && !stays_active_admin {
        ensure_not_last_active_admin(&user.id, conn).await?;
    }

    let mut active: users::ActiveModel = user.into();
    if let Some(username) = payload.username {
        active.username = Set(username.trim().to_owned());
    }
    if let Some(password) = payload.password {
        active.password = Set(utils::hash_password(&password)?);
    }
    if let Some(role) = payload.role {
        active.role = Set(role.as_str().to_owned());
    }
    if let Some(is_active) = payload.is_active {
        active.is_active = Set(is_active);
    }
    if let Some(employee_id) = payload.employee_id {
        active.employee_id = Set(Some(employee_id));
    }
    Ok(active.update(conn).await?.into())
}
