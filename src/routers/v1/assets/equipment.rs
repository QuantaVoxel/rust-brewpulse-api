use salvo::prelude::*;

use crate::handlers::v1::assets::equipment as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("equipment")
        .get(h::list_equipment)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_equipment))
        .push(
            Router::with_path("{id}")
                .get(h::get_equipment)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_equipment)
                        .delete(h::delete_equipment),
                )
                .push(Router::with_path("fermentation-logs").get(h::list_equipment_fermentation_logs))
                .push(Router::with_path("bright-tank-logs").get(h::list_equipment_bright_tank_logs))
                .push(Router::with_path("maintenance-logs").get(h::list_equipment_maintenance_logs)),
        )
}
