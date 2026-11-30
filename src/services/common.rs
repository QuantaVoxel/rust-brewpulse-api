#![allow(dead_code)]

use salvo::oapi::ToSchema;
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, Order, PaginatorTrait, PrimaryKeyTrait,
    QueryOrder, QuerySelect, Select,
};
use validator::Validate;

use crate::dtos::{PaginatedResponse, PaginationQuery};
use crate::{AppError, AppResult};

/// Applies whitelisted column sorting to a SeaORM `Select` query.
/// Supports `-field` for descending order and `field` for ascending order.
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

/// Validates pagination, applies whitelisted sorting, counts total rows, and maps rows to DTO `R`.
pub async fn paginate_select<E, C, R>(
    select: Select<E>,
    query: &PaginationQuery,
    default_col: C,
    default_order: Order,
    whitelist: &[(&str, C)],
    conn: &DatabaseConnection,
) -> AppResult<PaginatedResponse<R>>
where
    E: EntityTrait,
    E::Model: Sync + 'static,
    C: ColumnTrait + Copy,
    R: From<E::Model> + ToSchema + 'static,
{
    query.validate()?;
    let sorted = apply_sort(select, query.sort.as_deref(), default_col, default_order, whitelist)?;
    paginate_sorted(sorted, query, conn).await
}

/// Validates pagination, counts total rows on an already-sorted `Select<E>`, and maps rows to DTO `R`.
pub async fn paginate_sorted<E, R>(
    sorted: Select<E>,
    query: &PaginationQuery,
    conn: &DatabaseConnection,
) -> AppResult<PaginatedResponse<R>>
where
    E: EntityTrait,
    E::Model: Sync + 'static,
    R: From<E::Model> + ToSchema + 'static,
{
    query.validate()?;
    let total = sorted.clone().count(conn).await?;
    let limit = query.limit();
    let data = sorted
        .offset(query.offset())
        .limit(limit)
        .all(conn)
        .await?
        .into_iter()
        .map(R::from)
        .collect();
    Ok(PaginatedResponse::new(data, total, query.page, limit))
}

pub async fn find_or_404<E>(
    id: i32,
    entity_name: &str,
    conn: &DatabaseConnection,
) -> AppResult<E::Model>
where
    E: EntityTrait,
    E::PrimaryKey: PrimaryKeyTrait<ValueType = i32>,
{
    E::find_by_id(id)
        .one(conn)
        .await?
        .ok_or_else(|| AppError::not_found(format!("{entity_name} {id} not found")))
}

pub async fn delete_or_404<E>(
    id: i32,
    entity_name: &str,
    conn: &DatabaseConnection,
) -> AppResult<()>
where
    E: EntityTrait,
    E::PrimaryKey: PrimaryKeyTrait<ValueType = i32>,
{
    let res = E::delete_by_id(id).exec(conn).await?;
    if res.rows_affected == 0 {
        return Err(AppError::not_found(format!("{entity_name} {id} not found")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{breweries, prelude::Breweries};
    use sea_orm::{DbBackend, QueryTrait};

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
