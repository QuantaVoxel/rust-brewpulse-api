use salvo::prelude::*;

pub mod customers;
pub mod sales_order_items;
pub mod sales_orders;
pub mod shipments;

pub fn router() -> Router {
    Router::new()
        .push(customers::router())
        .push(sales_orders::router())
        .push(sales_order_items::router())
        .push(shipments::router())
}
