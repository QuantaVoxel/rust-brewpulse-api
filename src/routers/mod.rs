use salvo::oapi::ToSchema;
use salvo::prelude::*;

mod auth;
mod demo;
mod health;
mod user;

use crate::models::{PaginatedResponse, SafeUser};
use crate::{config, hoops};

pub fn root() -> Router {
    let router = Router::new()
        .hoop(Logger::new())
        .get(demo::hello)
        .push(Router::with_path("health").get(health::health_check))
        .push(
            Router::with_path("api")
                .push(Router::with_path("login").post(auth::post_login))
                .push(
                    Router::with_path("users")
                        .hoop(hoops::auth_hoop(&config::get().jwt))
                        .get(user::list_users)
                        .post(user::create_user)
                        .push(
                            Router::with_path("{user_id}")
                                .put(user::update_user)
                                .delete(user::delete_user),
                        ),
                )
                .push(
                    Router::with_path("v1")
                        .hoop(hoops::auth_hoop(&config::get().jwt)),
                ),
        );
    let mut doc = OpenApi::new("Brewery Production API", "0.1.1").merge_router(&router);
    let _ = PaginatedResponse::<SafeUser>::to_schema(&mut doc.components);
    router
        .unshift(doc.into_router("/api-doc/openapi.json"))
        .unshift(Scalar::new("/api-doc/openapi.json").into_router("scalar"))
}
