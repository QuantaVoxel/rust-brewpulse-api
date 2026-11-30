use salvo::prelude::*;

use crate::handlers::v1::formulation::yeast_strains as h;

pub fn router() -> Router {
    Router::with_path("yeast-strains")
        .get(h::list_yeast_strains)
        .post(h::create_yeast_strain)
        .push(
            Router::with_path("{id}")
                .get(h::get_yeast_strain)
                .patch(h::update_yeast_strain)
                .delete(h::delete_yeast_strain)
                .push(Router::with_path("yeast-generations").get(h::list_yeast_strain_generations)),
        )
}
