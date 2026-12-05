use laravel::inertia;
use laravel::prelude::*;

/// Placeholder "Request access" handler (spec 001, decision D-02).
///
/// Validates the visitor's name and work email and flashes a confirmation,
/// then redirects back. Nothing is stored, no email is sent, and nothing is
/// logged: the real behavior (waitlist, email, CRM) is an open item for Ian
/// (brief open item 1). Do not extend this handler into a waitlist without
/// a new brief and Ian's decision.
#[laravel::input]
#[validate(anyone)]
pub struct RequestAccess {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
}

pub async fn store(Valid(_form): Valid<RequestAccess>) -> laravel::Result<Redirect> {
    inertia::flash("access_requested", "Thanks — we'll be in touch.")?;

    Ok(Redirect::back())
}
