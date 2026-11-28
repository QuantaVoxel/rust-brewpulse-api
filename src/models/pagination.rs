#![allow(dead_code)]

use salvo::oapi::ToSchema;
use salvo::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, Order, QueryOrder, Select};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{AppError, AppResult};

pub const DEFAULT_PAGE: u64 = 1;
pub const DEFAULT_PER_PAGE: u64 = 20;
pub const MAX_PER_PAGE: u64 = 100;

/// Standard paginated response envelope matching `docs/API_DOCS.md`.
#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedResponse<T: ToSchema + 'static> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
    pub total_pages: u64,
}

#[allow(dead_code)]
impl<T: ToSchema + 'static> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, total: u64, page: u64, per_page: u64) -> Self {
        let total_pages = if per_page == 0 {
            0
        } else {
            total.div_ceil(per_page)
        };
        Self {
            data,
            total,
            page,
            per_page,
            total_pages,
        }
    }
}

/// Standard pagination & sorting query parameters for `/api/v1` collection endpoints.
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize, Validate, Extractible, ToSchema)]
#[salvo(extract(default_source(from = "query")))]
pub struct PaginationQuery {
    #[serde(default = "default_page")]
    #[validate(range(min = 1, message = "page must be at least 1"))]
    pub page: u64,
    #[serde(default = "default_per_page")]
    #[validate(range(min = 1, max = 100, message = "per_page must be between 1 and 100"))]
    pub per_page: u64,
    pub sort: Option<String>,
}

impl Default for PaginationQuery {
    fn default() -> Self {
        Self {
            page: DEFAULT_PAGE,
            per_page: DEFAULT_PER_PAGE,
            sort: None,
        }
    }
}

#[allow(dead_code)]
impl PaginationQuery {
    pub fn offset(&self) -> u64 {
        (self.page.saturating_sub(1)).saturating_mul(self.per_page)
    }

    pub fn limit(&self) -> u64 {
        self.per_page.clamp(1, MAX_PER_PAGE)
    }
}

fn default_page() -> u64 {
    DEFAULT_PAGE
}

fn default_per_page() -> u64 {
    DEFAULT_PER_PAGE
}

/// Applies whitelisted column sorting to a SeaORM `Select` query.
/// Supports `-field` for descending order and `field` for ascending order.
#[allow(dead_code)]
pub fn apply_sort<E, C>(
    select: Select<E>,
    sort: Option<&str>,
    default_col: C,
    default_order: Order,
    whitelist: &[(&str, C)],
) -> AppResult<Select<E>>
where
    E: EntityTrait,
    C: ColumnTrait + Copy,
{
    let Some(raw) = sort.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(select.order_by(default_col, default_order));
    };
    let (desc, field) = match raw.strip_prefix('-') {
        Some(f) => (true, f.trim()),
        None => (false, raw),
    };
    let Some(&(_, col)) = whitelist.iter().find(|&&(name, _)| name == field) else {
        let allowed = whitelist
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
        return Err(AppError::bad_request(format!(
            "Invalid sort field '{field}'. Allowed fields: {allowed}"
        )));
    };
    let order = if desc { Order::Desc } else { Order::Asc };
    Ok(select.order_by(col, order))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{breweries, prelude::Breweries};
    use sea_orm::{DbBackend, QueryTrait};

    #[test]
    fn test_paginated_response_total_pages() {
        let resp = PaginatedResponse::new(vec![1_i32, 2], 45, 1, 20);
        assert_eq!(resp.total_pages, 3);
        assert_eq!(resp.page, 1);
        assert_eq!(resp.per_page, 20);

        let empty = PaginatedResponse::<i32>::new(vec![], 0, 1, 20);
        assert_eq!(empty.total_pages, 0);
    }

    #[test]
    fn test_pagination_query_validation_and_bounds() {
        let q = PaginationQuery::default();
        assert!(q.validate().is_ok());
        assert_eq!(q.offset(), 0);
        assert_eq!(q.limit(), 20);

        let bad_page = PaginationQuery {
            page: 0,
            per_page: 20,
            sort: None,
        };
        assert!(bad_page.validate().is_err());

        let bad_per_page = PaginationQuery {
            page: 1,
            per_page: 101,
            sort: None,
        };
        assert!(bad_per_page.validate().is_err());
    }

    #[test]
    fn test_apply_sort_whitelist_and_direction() {
        let whitelist = &[
            ("id", breweries::Column::Id),
            ("name", breweries::Column::Name),
        ];

        let asc_sql = apply_sort(
            Breweries::find(),
            Some("name"),
            breweries::Column::Id,
            Order::Asc,
            whitelist,
        )
        .unwrap()
        .build(DbBackend::Postgres)
        .to_string();
        assert!(asc_sql.contains(r#"ORDER BY "breweries"."name" ASC"#));

        let desc_sql = apply_sort(
            Breweries::find(),
            Some("-name"),
            breweries::Column::Id,
            Order::Asc,
            whitelist,
        )
        .unwrap()
        .build(DbBackend::Postgres)
        .to_string();
        assert!(desc_sql.contains(r#"ORDER BY "breweries"."name" DESC"#));

        let invalid = apply_sort(
            Breweries::find(),
            Some("unknown_col"),
            breweries::Column::Id,
            Order::Asc,
            whitelist,
        );
        assert!(invalid.is_err());
    }
}
