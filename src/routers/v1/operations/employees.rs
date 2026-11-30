use salvo::prelude::*;

use crate::handlers::v1::operations::employees as h;

pub fn router() -> Router {
    Router::with_path("employees")
        .get(h::list_employees)
        .post(h::create_employee)
        .push(
            Router::with_path("{id}")
                .get(h::get_employee)
                .patch(h::update_employee)
                .delete(h::delete_employee)
                .push(Router::with_path("maintenance-logs").get(h::list_employee_maintenance_logs))
                .push(Router::with_path("lab-tests").get(h::list_employee_lab_tests))
                .push(Router::with_path("sensory-results").get(h::list_employee_sensory_results))
                .push(Router::with_path("waste-logs").get(h::list_employee_waste_logs)),
        )
}
