use salvo::prelude::*;

use crate::handlers::v1::formulation::beer_styles as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("beer-styles")
        .get(h::list_beer_styles)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_beer_style))
        .push(
            Router::with_path("{id}")
                .get(h::get_beer_style)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_beer_style)
                        .delete(h::delete_beer_style),
                )
                .push(Router::with_path("recipes").get(h::list_beer_style_recipes)),
        )
}
