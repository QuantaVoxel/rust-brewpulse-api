use salvo::prelude::*;

use crate::handlers::v1::admin_users as h;
use crate::hoops;

pub fn router() -> Router {
    Router::with_path("admin")
        .hoop(hoops::require_admin())
        .push(
            Router::with_path("users")
                .get(h::list_admin_users)
                .post(h::create_admin_user)
                .push(
                    Router::with_path("{user_id}")
                        .get(h::get_admin_user)
                        .patch(h::update_admin_user)
                        .delete(h::delete_admin_user),
                ),
        )
}
