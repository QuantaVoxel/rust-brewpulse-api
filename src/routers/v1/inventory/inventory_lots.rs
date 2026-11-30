use salvo::prelude::*;

use crate::handlers::v1::inventory::inventory_lots as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("inventory-lots")
        .get(h::list_inventory_lots)
        .post(h::create_inventory_lot)
        .push(Router::with_path("expiring").get(h::list_expiring_inventory_lots))
        .push(
            Router::with_path("{id}")
                .get(h::get_inventory_lot)
                .patch(h::update_inventory_lot)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_inventory_lot),
                )
                .push(
                    Router::with_path("dry-hopping-logs")
                        .get(h::list_inventory_lot_dry_hopping_logs),
                ),
        )
}
