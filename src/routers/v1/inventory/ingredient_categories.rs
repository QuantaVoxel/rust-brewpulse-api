use salvo::prelude::*;

use crate::handlers::v1::inventory::ingredient_categories as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("ingredient-categories")
        .get(h::list_ingredient_categories)
        .push(
            Router::new()
                .hoop(hoops::require_admin())
                .post(h::create_ingredient_category),
        )
        .push(
            Router::with_path("{id}")
                .get(h::get_ingredient_category)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_ingredient_category)
                        .delete(h::delete_ingredient_category),
                )
                .push(Router::with_path("ingredients").get(h::list_category_ingredients)),
        )
}
