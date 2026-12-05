use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::access;

pub fn routes(route: &mut Router) {
    route.inertia("/", "Landing");

    route.post("/request-access", access::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
