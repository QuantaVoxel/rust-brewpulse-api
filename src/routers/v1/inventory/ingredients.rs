use salvo::prelude::*;

use crate::handlers::v1::inventory::ingredients as h;

pub fn router() -> Router {
    Router::with_path("ingredients")
        .get(h::list_ingredients)
        .post(h::create_ingredient)
        .push(
            Router::with_path("{id}")
                .get(h::get_ingredient)
                .patch(h::update_ingredient)
                .delete(h::delete_ingredient)
                .push(Router::with_path("inventory-lots").get(h::list_ingredient_inventory_lots))
                .push(
                    Router::with_path("recipe-ingredients")
                        .get(h::list_ingredient_recipe_ingredients),
                ),
        )
}
