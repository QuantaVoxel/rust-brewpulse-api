use salvo::prelude::*;

pub mod beer_styles;
pub mod recipe_ingredients;
pub mod recipes;
pub mod yeast_generations;
pub mod yeast_strains;

pub fn router() -> Router {
    Router::new()
        .push(beer_styles::router())
        .push(recipes::router())
        .push(recipe_ingredients::router())
        .push(yeast_strains::router())
        .push(yeast_generations::router())
}
