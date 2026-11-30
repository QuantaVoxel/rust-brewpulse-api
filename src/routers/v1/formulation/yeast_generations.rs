use salvo::prelude::*;

use crate::handlers::v1::formulation::yeast_generations as h;

pub fn router() -> Router {
    Router::with_path("yeast-generations")
        .get(h::list_yeast_generations)
        .post(h::create_yeast_generation)
        .push(
            Router::with_path("{id}")
                .get(h::get_yeast_generation)
                .patch(h::update_yeast_generation)
                .delete(h::delete_yeast_generation)
                .push(Router::with_path("batches").get(h::list_yeast_generation_batches)),
        )
}
