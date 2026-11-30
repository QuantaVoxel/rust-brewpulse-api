use salvo::prelude::*;

use crate::handlers::auth;
use crate::{config, hoops};

pub fn router() -> Router {
    Router::new()
        .push(Router::with_path("login").post(auth::post_login))
        .push(
            Router::with_path("auth")
                .hoop(hoops::auth_hoop(&config::get().jwt))
                .push(Router::with_path("me").get(auth::get_me))
                .push(Router::with_path("change-password").post(auth::post_change_password)),
        )
}
