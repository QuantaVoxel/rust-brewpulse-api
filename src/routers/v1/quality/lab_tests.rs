use salvo::prelude::*;

use crate::handlers::v1::quality::lab_tests as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("lab-tests")
        .get(h::list_lab_tests)
        .post(h::create_lab_test)
        .push(
            Router::with_path("{id}")
                .get(h::get_lab_test)
                .patch(h::update_lab_test)
                .push(Router::new().hoop(hoops::require_admin()).delete(h::delete_lab_test)),
        )
}
