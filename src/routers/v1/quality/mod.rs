use salvo::prelude::*;

pub mod lab_tests;
pub mod quality_parameters;
pub mod sensory_panels;
pub mod sensory_results;

pub fn router() -> Router {
    Router::new()
        .push(quality_parameters::router())
        .push(lab_tests::router())
        .push(sensory_panels::router())
        .push(sensory_results::router())
}
