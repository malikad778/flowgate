use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::hooks;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/hooks/{flow:slug}", hooks::receive);

    route.fallback(async || laravel::abort(404));
}
