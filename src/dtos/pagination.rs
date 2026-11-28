#![allow(dead_code)]

use salvo::oapi::{ToParameters, ToSchema};
use serde::{Deserialize, Serialize};
use validator::Validate;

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
#[derive(Debug, Clone, Deserialize, Validate, ToParameters, ToSchema)]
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
