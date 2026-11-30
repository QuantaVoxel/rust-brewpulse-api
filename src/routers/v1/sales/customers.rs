use salvo::prelude::*;

use crate::handlers::v1::sales::customers as h;

pub fn router() -> Router {
    Router::with_path("customers")
        .get(h::list_customers)
        .post(h::create_customer)
        .push(
            Router::with_path("{id}")
                .get(h::get_customer)
                .patch(h::update_customer)
                .delete(h::delete_customer)
                .push(Router::with_path("sales-orders").get(h::list_customer_sales_orders)),
        )
}
