use salvo::oapi::security::{Http, HttpAuthScheme, SecurityScheme};
use salvo::oapi::ToSchema;
use salvo::prelude::*;

pub mod auth;
pub mod health;
pub mod users;
pub mod v1;

use crate::dtos::{PaginatedResponse, SafeUser};
use crate::handlers::demo;
use crate::{error, hoops};

pub fn service() -> Service {
    Service::new(root())
        .hoop(hoops::cors_hoop())
        .catcher(error::json_catcher())
}

pub fn root() -> Router {
    let router = Router::new()
        .hoop(Logger::new())
        .get(demo::hello)
        .push(health::router())
        .push(
            Router::with_path("api")
                .push(auth::router())
                .push(users::router())
                .push(v1::router()),
        );

    let mut doc = OpenApi::new("Brewery Production API", "0.1.1")
        .add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer).bearer_format("JWT")),
        )
        .merge_router(&router);
    let _ = PaginatedResponse::<SafeUser>::to_schema(&mut doc.components);

    router
        .unshift(doc.into_router("/api-doc/openapi.json"))
        .unshift(Scalar::new("/api-doc/openapi.json").into_router("scalar"))
}
