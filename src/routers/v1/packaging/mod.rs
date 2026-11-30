use salvo::prelude::*;

pub mod packaged_inventory;
pub mod packaging_runs;
pub mod packaging_types;

pub fn router() -> Router {
    Router::new()
        .push(packaging_types::router())
        .push(packaging_runs::router())
        .push(packaged_inventory::router())
}
