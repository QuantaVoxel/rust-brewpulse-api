use salvo::prelude::*;

use crate::handlers::v1::operations::departments as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("departments")
        .get(h::list_departments)
        .push(Router::new().hoop(hoops::require_admin()).post(h::create_department))
        .push(
            Router::with_path("{id}")
                .get(h::get_department)
                .push(
                    Router::new()
                        .hoop(hoops::require_admin())
                        .patch(h::update_department)
                        .delete(h::delete_department),
                )
                .push(Router::with_path("employees").get(h::list_department_employees)),
        )
}
