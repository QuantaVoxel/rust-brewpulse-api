use salvo::prelude::*;

use crate::handlers::v1::sales::sales_orders as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("sales-orders")
        .get(h::list_sales_orders)
        .post(h::create_sales_order)
        .push(
            Router::with_path("{id}")
                .get(h::get_sales_order)
                .patch(h::update_sales_order)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_sales_order),
                )
                .push(Router::with_path("items").get(h::list_sales_order_items))
                .push(Router::with_path("shipments").get(h::list_sales_order_shipments)),
        )
}
