use salvo::prelude::*;

pub mod admin_users;
pub mod assets;
pub mod formulation;
pub mod inventory;
pub mod operations;
pub mod packaging;
pub mod production;
pub mod quality;
pub mod sales;

use crate::{config, hoops};

pub fn router() -> Router {
    Router::with_path("v1")
        .hoop(hoops::auth_hoop(&config::get().jwt))
        .push(admin_users::router())
        .push(operations::router())
        .push(assets::router())
        .push(inventory::router())
        .push(formulation::router())
        .push(production::router())
        .push(quality::router())
        .push(packaging::router())
        .push(sales::router())
}
