use salvo::prelude::*;

pub mod ingredient_categories;
pub mod ingredients;
pub mod inventory_lots;
pub mod suppliers;

pub fn router() -> Router {
    Router::new()
        .push(ingredient_categories::router())
        .push(ingredients::router())
        .push(suppliers::router())
        .push(inventory_lots::router())
}
