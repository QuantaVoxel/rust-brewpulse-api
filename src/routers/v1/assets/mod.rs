use salvo::prelude::*;

pub mod equipment;
pub mod equipment_types;
pub mod maintenance_logs;

pub fn router() -> Router {
    Router::new()
        .push(equipment_types::router())
        .push(equipment::router())
        .push(maintenance_logs::router())
}
