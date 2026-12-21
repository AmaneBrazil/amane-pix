use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::{auth::Authenticate, auth::RequireVerifiedEmail, http::middleware::Throttle};

use crate::http::handlers::{auth, dashboard, users, users_verification, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.post("/register", users::register);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.middleware(Authenticate).group(|route| {
        route.get("/verify-email", users_verification::notice);

        route
            .post("/verify-email", users_verification::resend)
            .middleware(Throttle::new(Limit::per_minute(6)).bucket("verification-resend"));

        route
            .get("/verify-email/{id}/{hash}", users_verification::verify)
            .middleware(Throttle::new(Limit::per_minute(6)).bucket("verification-verify"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
        route.get("/dashboard", dashboard::show);
    });

    route.fallback(async || laravel::abort(404));
}
