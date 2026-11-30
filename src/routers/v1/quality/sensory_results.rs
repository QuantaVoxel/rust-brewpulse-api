use salvo::prelude::*;

use crate::handlers::v1::quality::sensory_results as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("sensory-results")
        .get(h::list_sensory_results)
        .post(h::create_sensory_result)
        .push(
            Router::with_path("{id}")
                .get(h::get_sensory_result)
                .patch(h::update_sensory_result)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .delete(h::delete_sensory_result),
                ),
        )
}
