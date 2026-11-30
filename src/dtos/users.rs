use std::str::FromStr;

use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::dtos::auth::UserRole;
use crate::entities::users;

#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct SafeUser {
    pub id: String,
    pub username: String,
    pub role: UserRole,
    pub is_active: bool,
    pub employee_id: Option<i32>,
}

impl From<users::Model> for SafeUser {
    fn from(m: users::Model) -> Self {
        let role = UserRole::from_str(&m.role).unwrap_or(UserRole::Employee);
        Self {
            id: m.id,
            username: m.username,
            role,
            is_active: m.is_active,
            employee_id: m.employee_id,
        }
    }
}

#[derive(Deserialize, Debug, Validate, ToSchema, Default)]
pub struct CreateUserRequest {
    #[validate(length(min = 5, message = "username length must be at least 5"))]
    pub username: String,
    #[validate(length(min = 6, message = "password length must be at least 6"))]
    pub password: String,
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
}

#[derive(Deserialize, Debug, Validate, ToSchema)]
pub struct UpdateUserRequest {
    #[validate(length(min = 5, message = "username length must be at least 5"))]
    pub username: String,
    #[validate(length(min = 6, message = "password length must be at least 6"))]
    pub password: String,
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
}

#[derive(Deserialize, Debug, Validate, ToSchema)]
pub struct AdminUpdateUserRequest {
    #[validate(length(min = 5, message = "username length must be at least 5"))]
    pub username: Option<String>,
    #[validate(length(min = 6, message = "password length must be at least 6"))]
    pub password: Option<String>,
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
    #[validate(range(min = 1, message = "employee_id must be positive"))]
    pub employee_id: Option<i32>,
}

#[derive(Debug, Deserialize, ToParameters)]
#[salvo(extract(default_source(from = "query")))]
pub struct AdminUserFilterQuery {
    pub username: Option<String>,
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToParameters, ToSchema)]
#[salvo(extract(default_source(from = "query")))]
pub struct UserListQuery {
    pub username: Option<String>,
    #[serde(default = "default_page")]
    pub current_page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}

fn default_page_size() -> u64 {
    10
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserListResponse {
    pub data: Vec<SafeUser>,
    pub total: u64,
    pub current_page: u64,
    pub page_size: u64,
}
