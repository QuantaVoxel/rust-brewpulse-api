use salvo::prelude::*;

use crate::handlers::v1::packaging::packaging_types as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("packaging-types")
        .get(h::list_packaging_types)
        .push(
            Router::new()
                .hoop(hoops::require_admin())
                .post(h::create_packaging_type),
        )
        .push(
            Router::with_path("{id}")
                .get(h::get_packaging_type)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_packaging_type)
                        .delete(h::delete_packaging_type),
                )
                .push(Router::with_path("packaging-runs").get(h::list_packaging_type_runs)),
        )
}
