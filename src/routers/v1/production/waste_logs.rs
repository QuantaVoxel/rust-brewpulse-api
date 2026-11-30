use salvo::prelude::*;

use crate::handlers::v1::production::waste_logs as h;

pub fn router() -> Router {
    Router::with_path("waste-logs")
        .get(h::list_waste_logs)
        .post(h::create_waste_log)
        .push(
            Router::with_path("{id}")
                .get(h::get_waste_log)
                .patch(h::update_waste_log)
                .delete(h::delete_waste_log),
        )
}
