use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{approvals, auth, flows, runs};

pub fn routes(route: &mut Router) {
    route.get("/approvals/{node}/decided", approvals::decided);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/", flows::index);
        route.get("/flows", flows::index);
        route.post("/flows", flows::store);
        route.post("/flows/from-template/{slug}", flows::from_template);
        route.get("/flows/{flow}", flows::show);
        route.put("/flows/{flow}/draft", flows::save_draft);
        route.post("/flows/{flow}/publish", flows::publish);
        route.post("/flows/{flow}/runs", flows::run_now);
        route.get("/flows/{flow}/runs", runs::index);
        route.delete("/flows/{flow}", flows::destroy);

        route.get("/runs/{flow_run}", runs::show);
        route.post("/runs/{flow_run}/cancel", runs::cancel);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
