use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::handlers::{auth, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
    });

    route.fallback(async || laravel::abort(404));
}
