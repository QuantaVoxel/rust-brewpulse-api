use salvo::prelude::*;

use crate::AppResult;

#[handler]
pub async fn hello() -> AppResult<&'static str> {
    Ok("Hello World from salvo")
}
