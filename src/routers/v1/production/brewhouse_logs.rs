use salvo::prelude::*;

use crate::handlers::v1::production::brewhouse_logs as h;

pub fn router() -> Router {
    Router::with_path("brewhouse-logs")
        .get(h::list_brewhouse_logs)
        .post(h::create_brewhouse_log)
        .push(
            Router::with_path("{id}")
                .get(h::get_brewhouse_log)
                .patch(h::update_brewhouse_log)
                .delete(h::delete_brewhouse_log),
        )
}
