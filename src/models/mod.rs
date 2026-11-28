use salvo::oapi::ToSchema;
use serde::Serialize;

pub mod pagination;
#[allow(unused_imports)]
pub use pagination::{apply_sort, PaginatedResponse, PaginationQuery};

#[derive(Serialize, ToSchema, Debug)]
pub struct SafeUser {
    pub id: String,
    pub username: String,
}
