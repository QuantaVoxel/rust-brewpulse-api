use salvo::prelude::*;

use crate::handlers::users;
use crate::{config, hoops};

pub fn router() -> Router {
    Router::with_path("users")
        .hoop(hoops::auth_hoop(&config::get().jwt))
        .hoop(hoops::require_admin())
        .get(users::list_users)
        .post(users::create_user)
        .push(
            Router::with_path("{user_id}")
                .put(users::update_user)
                .delete(users::delete_user),
        )
}
