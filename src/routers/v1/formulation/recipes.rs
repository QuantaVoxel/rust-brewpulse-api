use salvo::prelude::*;

use crate::handlers::v1::formulation::recipes as h;

pub fn router() -> Router {
    Router::with_path("recipes")
        .get(h::list_recipes)
        .post(h::create_recipe)
        .push(
            Router::with_path("{id}")
                .get(h::get_recipe)
                .patch(h::update_recipe)
                .delete(h::delete_recipe)
                .push(Router::with_path("batches").get(h::list_recipe_batches))
                .push(
                    Router::with_path("recipe-ingredients")
                        .get(h::list_recipe_recipe_ingredients),
                ),
        )
}
