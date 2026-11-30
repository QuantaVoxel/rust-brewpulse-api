use salvo::prelude::*;

use crate::handlers::v1::sales::shipments as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("shipments")
        .get(h::list_shipments)
        .post(h::create_shipment)
        .push(
            Router::with_path("{id}")
                .get(h::get_shipment)
                .patch(h::update_shipment)
                .push(Router::new().hoop(hoops::require_admin()).delete(h::delete_shipment)),
        )
}
