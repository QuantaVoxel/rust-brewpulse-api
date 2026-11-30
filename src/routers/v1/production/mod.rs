use salvo::prelude::*;

pub mod batches;
pub mod brewhouse_logs;
pub mod bright_tank_logs;
pub mod dry_hopping_logs;
pub mod fermentation_logs;
pub mod waste_logs;

pub fn router() -> Router {
    Router::new()
        .push(batches::router())
        .push(brewhouse_logs::router())
        .push(fermentation_logs::router())
        .push(dry_hopping_logs::router())
        .push(bright_tank_logs::router())
        .push(waste_logs::router())
}
