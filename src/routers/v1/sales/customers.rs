use salvo::prelude::*;

use crate::handlers::v1::sales::customers as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("customers")
        .get(h::list_customers)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_customer))
        .push(
            Router::with_path("{id}")
                .get(h::get_customer)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_customer)
                        .delete(h::delete_customer),
                )
                .push(Router::with_path("sales-orders").get(h::list_customer_sales_orders)),
        )
}
