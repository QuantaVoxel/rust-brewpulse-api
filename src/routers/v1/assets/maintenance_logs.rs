use salvo::prelude::*;

use crate::handlers::v1::assets::maintenance_logs as h;

pub fn router() -> Router {
    Router::with_path("maintenance-logs")
        .get(h::list_maintenance_logs)
        .post(h::create_maintenance_log)
        .push(
            Router::with_path("{id}")
                .get(h::get_maintenance_log)
                .patch(h::update_maintenance_log)
                .delete(h::delete_maintenance_log),
        )
}
