use salvo::prelude::*;

use crate::handlers::v1::quality::quality_parameters as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("quality-parameters")
        .get(h::list_quality_parameters)
        .push(
            Router::new()
                .hoop(hoops::require_admin())
                .post(h::create_quality_parameter),
        )
        .push(
            Router::with_path("{id}")
                .get(h::get_quality_parameter)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_quality_parameter)
                        .delete(h::delete_quality_parameter),
                )
                .push(Router::with_path("lab-tests").get(h::list_quality_parameter_lab_tests)),
        )
}
