use salvo::prelude::*;

use crate::handlers::v1::operations::breweries as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("breweries")
        .get(h::list_breweries)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_brewery))
        .push(
            Router::with_path("{id}")
                .get(h::get_brewery)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_brewery)
                        .delete(h::delete_brewery),
                )
                .push(Router::with_path("departments").get(h::list_brewery_departments))
                .push(Router::with_path("equipment").get(h::list_brewery_equipment)),
        )
}
