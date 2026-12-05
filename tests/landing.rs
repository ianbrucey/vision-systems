use laravel::testing::prelude::*;

/// The landing page is a client-side Inertia page (SSR off), so the server
/// response carries the page payload, not rendered HTML. The headline and
/// sections are verified in the headless-browser check, not here: this
/// test asserts the route serves the Landing component.
#[laravel::test]
async fn the_landing_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_see(r#""component":"Landing""#);
}

#[laravel::test]
async fn request_access_accepts_a_valid_request(app: Application) {
    app.post("/request-access")
        .from("/")
        .form([("name", "Taylor"), ("email", "taylor@example.com")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Thanks — we'll be in touch.");
}

#[laravel::test]
async fn request_access_rejects_an_invalid_email(app: Application) {
    app.post("/request-access")
        .from("/")
        .form([("name", "Taylor"), ("email", "not-an-email")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
}

#[laravel::test]
async fn request_access_requires_a_name(app: Application) {
    app.post("/request-access")
        .from("/")
        .form([("name", ""), ("email", "taylor@example.com")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
}
