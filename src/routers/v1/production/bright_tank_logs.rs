use salvo::prelude::*;

use crate::handlers::v1::production::bright_tank_logs as h;

pub fn router() -> Router {
    Router::with_path("bright-tank-logs")
        .get(h::list_bright_tank_logs)
        .post(h::create_bright_tank_log)
        .push(
            Router::with_path("{id}")
                .get(h::get_bright_tank_log)
                .patch(h::update_bright_tank_log)
                .delete(h::delete_bright_tank_log),
        )
}
