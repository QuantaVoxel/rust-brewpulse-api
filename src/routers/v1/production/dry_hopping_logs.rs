use salvo::prelude::*;

use crate::handlers::v1::production::dry_hopping_logs as h;

pub fn router() -> Router {
    Router::with_path("dry-hopping-logs")
        .get(h::list_dry_hopping_logs)
        .post(h::create_dry_hopping_log)
        .push(
            Router::with_path("{id}")
                .get(h::get_dry_hopping_log)
                .patch(h::update_dry_hopping_log)
                .delete(h::delete_dry_hopping_log),
        )
}
