use salvo::prelude::*;

use crate::handlers::auth;

pub fn router() -> Router {
    Router::with_path("login").post(auth::post_login)
}
