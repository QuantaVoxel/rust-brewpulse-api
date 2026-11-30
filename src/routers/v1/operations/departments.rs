use salvo::prelude::*;

use crate::handlers::v1::operations::departments as h;

pub fn router() -> Router {
    Router::with_path("departments")
        .get(h::list_departments)
        .post(h::create_department)
        .push(
            Router::with_path("{id}")
                .get(h::get_department)
                .patch(h::update_department)
                .delete(h::delete_department)
                .push(Router::with_path("employees").get(h::list_department_employees)),
        )
}
