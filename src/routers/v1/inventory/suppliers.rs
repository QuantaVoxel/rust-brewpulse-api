use salvo::prelude::*;

use crate::handlers::v1::inventory::suppliers as h;

pub fn router() -> Router {
    Router::with_path("suppliers")
        .get(h::list_suppliers)
        .post(h::create_supplier)
        .push(
            Router::with_path("{id}")
                .get(h::get_supplier)
                .patch(h::update_supplier)
                .delete(h::delete_supplier)
                .push(Router::with_path("inventory-lots").get(h::list_supplier_inventory_lots)),
        )
}
