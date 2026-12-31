use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::access;
use crate::http::handlers::{admin, auth, dashboard, documents, invitations, matters, verification};

pub fn routes(route: &mut Router) {
    route.inertia("/", "Landing");

    route.post("/request-access", access::store);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/forgot-password", auth::show_forgot_password);
        route.post("/forgot-password", auth::send_reset_link);
        route.get("/reset-password/{token}", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route.get("/verify-email", verification::notice);
        route
            .post("/verify-email", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/dashboard", dashboard::show);

            route.get("/matters", matters::index);
            route.post("/matters", matters::store);
            route.get("/matters/{matter}", matters::show);
            route.get("/matters/{matter}/progress", matters::progress);
            route.post("/matters/{matter}/people", matters::store_grant);
            route.delete("/matters/{matter}/people/{matter_grant}", matters::destroy_grant);
            route.get("/matters/{matter}/search", documents::search);
            route
                .post("/matters/{matter}/documents", documents::store)
                .middleware(laravel::http::middleware::LimitUploads::megabytes(100));
            route.get("/matters/{matter}/documents/{document}", documents::show);
            route.get("/matters/{matter}/documents/{document}/progress", documents::progress);
            route.post("/matters/{matter}/documents/{document}/archive", documents::archive);
            route.get(
                "/matters/{matter}/documents/{document}/pages/{document_page}/file",
                documents::page_file,
            );
            route.get(
                "/matters/{matter}/documents/{document}/pages/{document_page}/thumb",
                documents::page_thumb,
            );
            route.post(
                "/matters/{matter}/documents/{document}/pages/{document_page}/retry",
                documents::retry_page,
            );
            route.post(
                "/matters/{matter}/documents/{document}/units/{text_unit}/correction",
                documents::correct_unit,
            );
        });

        route
            .post("/invitations/{token}/accept", invitations::accept)
            .middleware(RequireVerifiedEmail);

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.prefix("/admin").group(|route| {
                route.get("/invitations", admin::invitations::index);
                route.post("/invitations", admin::invitations::store);
                route.delete("/invitations/{invitation}", admin::invitations::destroy);

                route.get("/teams", admin::teams::index);
                route.post("/teams", admin::teams::store);
                route.get("/teams/{team}", admin::teams::show);
                route.patch("/teams/{team}", admin::teams::update);
                route.delete("/teams/{team}", admin::teams::destroy);
                route.post("/teams/{team}/members", admin::teams::add_member);
                route.delete("/teams/{team}/members/{user}", admin::teams::remove_member);

                route.get("/audit-events", admin::audit_events::index);
            });
        });
    });

    route.get("/invitations/{token}", invitations::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
