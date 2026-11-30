use salvo::prelude::*;

use crate::handlers::v1::packaging::packaged_inventory as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("packaged-inventory")
        .get(h::list_packaged_inventory)
        .post(h::create_packaged_inventory)
        .push(
            Router::with_path("{id}")
                .get(h::get_packaged_inventory)
                .patch(h::update_packaged_inventory)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_packaged_inventory),
                )
                .push(
                    Router::with_path("sales-order-items")
                        .get(h::list_packaged_inventory_order_items),
                )
                .push(Router::with_path("trace").get(h::trace_packaged_inventory)),
        )
}
