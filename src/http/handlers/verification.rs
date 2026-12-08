use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;
use serde_json::json;

use crate::http::handlers::audit;
use crate::http::handlers::dashboard;
use crate::models::User;
use crate::services::audit_logger::{AuditLogger, LogInput};

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render("auth/VerifyEmail", props! { "email" => &user.email }).into_response()
}

pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "We've sent you a new verification link."))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(
    user: Authenticated<User>,
    verification: EmailVerification<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(notice).with(
                "status",
                "That verification link has expired or is invalid. Please request a new one.",
            ));
        }

        return Err(error);
    }

    AuditLogger::log(
        LogInput::new(
            "auth.email.verified",
            audit::with_request(&request, json!({"email": user.email})),
        )
        .actor(&user),
    )
    .await?;

    Ok(Redirect::intended(dashboard::show, ()).with("status", "Your email is verified."))
}
