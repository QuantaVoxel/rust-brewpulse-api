use salvo::prelude::*;

use crate::handlers::v1::formulation::recipe_ingredients as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("recipe-ingredients")
        .get(h::list_recipe_ingredients)
        .push(
            Router::new()
                .hoop(hoops::require_admin())
                .post(h::create_recipe_ingredient),
        )
        .push(
            Router::with_path("{id}")
                .get(h::get_recipe_ingredient)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_recipe_ingredient)
                        .delete(h::delete_recipe_ingredient),
                ),
        )
}
