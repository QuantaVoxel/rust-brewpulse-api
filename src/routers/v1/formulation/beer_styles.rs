use salvo::prelude::*;

use crate::handlers::v1::formulation::beer_styles as h;

pub fn router() -> Router {
    Router::with_path("beer-styles")
        .get(h::list_beer_styles)
        .post(h::create_beer_style)
        .push(
            Router::with_path("{id}")
                .get(h::get_beer_style)
                .patch(h::update_beer_style)
                .delete(h::delete_beer_style)
                .push(Router::with_path("recipes").get(h::list_beer_style_recipes)),
        )
}
