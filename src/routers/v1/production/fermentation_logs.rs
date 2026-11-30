use salvo::prelude::*;

use crate::handlers::v1::production::fermentation_logs as h;

pub fn router() -> Router {
    Router::with_path("fermentation-logs")
        .get(h::list_fermentation_logs)
        .post(h::create_fermentation_log)
        .push(Router::with_path("bulk").post(h::bulk_create_fermentation_logs))
        .push(
            Router::with_path("{id}")
                .get(h::get_fermentation_log)
                .patch(h::update_fermentation_log)
                .delete(h::delete_fermentation_log),
        )
}
