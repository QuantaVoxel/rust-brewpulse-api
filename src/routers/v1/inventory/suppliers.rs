use salvo::prelude::*;

use crate::handlers::v1::inventory::suppliers as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("suppliers")
        .get(h::list_suppliers)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_supplier))
        .push(
            Router::with_path("{id}")
                .get(h::get_supplier)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_supplier)
                        .delete(h::delete_supplier),
                )
                .push(Router::with_path("inventory-lots").get(h::list_supplier_inventory_lots)),
        )
}
