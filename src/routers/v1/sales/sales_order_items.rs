use salvo::prelude::*;

use crate::handlers::v1::sales::sales_order_items as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("sales-order-items")
        .get(h::list_sales_order_items)
        .post(h::create_sales_order_item)
        .push(
            Router::with_path("{id}")
                .get(h::get_sales_order_item)
                .patch(h::update_sales_order_item)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_sales_order_item),
                ),
        )
}
