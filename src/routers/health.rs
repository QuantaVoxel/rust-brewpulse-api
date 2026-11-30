use salvo::prelude::*;

use crate::handlers::health;

pub fn router() -> Router {
    Router::with_path("health").get(health::health_check)
}
