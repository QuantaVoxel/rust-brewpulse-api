use salvo::prelude::*;

use crate::handlers::v1::quality::sensory_panels as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("sensory-panels")
        .get(h::list_sensory_panels)
        .post(h::create_sensory_panel)
        .push(
            Router::with_path("{id}")
                .get(h::get_sensory_panel)
                .patch(h::update_sensory_panel)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_sensory_panel),
                )
                .push(Router::with_path("sensory-results").get(h::list_sensory_panel_results)),
        )
}
