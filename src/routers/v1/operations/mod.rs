use salvo::prelude::*;

pub mod breweries;
pub mod departments;
pub mod employees;

pub fn router() -> Router {
    Router::new()
        .push(breweries::router())
        .push(departments::router())
        .push(employees::router())
}
