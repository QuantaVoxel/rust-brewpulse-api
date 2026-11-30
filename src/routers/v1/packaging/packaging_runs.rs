use salvo::prelude::*;

use crate::handlers::v1::packaging::packaging_runs as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("packaging-runs")
        .get(h::list_packaging_runs)
        .post(h::create_packaging_run)
        .push(
            Router::with_path("{id}")
                .get(h::get_packaging_run)
                .patch(h::update_packaging_run)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_packaging_run),
                )
                .push(
                    Router::with_path("packaged-inventories").get(h::list_packaging_run_inventories),
                ),
        )
}
