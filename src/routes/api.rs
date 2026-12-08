use crate::http::handlers::{health, users};
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));


    route.post("/register", users::register);

    route.fallback(async || laravel::abort(404));
}
