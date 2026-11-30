use salvo::prelude::*;

use crate::handlers::v1::formulation::recipe_ingredients as h;

pub fn router() -> Router {
    Router::with_path("recipe-ingredients")
        .get(h::list_recipe_ingredients)
        .post(h::create_recipe_ingredient)
        .push(
            Router::with_path("{id}")
                .get(h::get_recipe_ingredient)
                .patch(h::update_recipe_ingredient)
                .delete(h::delete_recipe_ingredient),
        )
}
