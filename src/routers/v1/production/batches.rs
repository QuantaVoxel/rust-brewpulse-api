use salvo::prelude::*;

use crate::handlers::v1::production::batches as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("batches")
        .get(h::list_batches)
        .post(h::create_batch)
        .push(
            Router::with_path("{id}")
                .get(h::get_batch)
                .patch(h::update_batch)
                .push(Router::new().hoop(hoops::require_admin()).delete(h::delete_batch))
                .push(Router::with_path("brewhouse-logs").get(h::list_batch_brewhouse_logs))
                .push(Router::with_path("fermentation-logs").get(h::list_batch_fermentation_logs))
                .push(Router::with_path("dry-hopping-logs").get(h::list_batch_dry_hopping_logs))
                .push(Router::with_path("bright-tank-logs").get(h::list_batch_bright_tank_logs))
                .push(Router::with_path("waste-logs").get(h::list_batch_waste_logs))
                .push(Router::with_path("lab-tests").get(h::list_batch_lab_tests))
                .push(Router::with_path("sensory-panels").get(h::list_batch_sensory_panels))
                .push(Router::with_path("packaging-runs").get(h::list_batch_packaging_runs))
                .push(Router::with_path("trace").get(h::trace_batch))
                .push(Router::with_path("audit").get(h::audit_batch)),
        )
}
