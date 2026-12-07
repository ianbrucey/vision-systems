use laravel::auth::{Auth, EmailVerification, Passwords};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::now;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::validation::invalid;

use crate::actions::invitations as invite_actions;
use crate::http::handlers::dashboard;
use crate::models::{Organization, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required)]
    invitation_token: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct InviteToken {
    #[default]
    token: String,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    rate_limit::check(&key, limit).await??;

    let user = match auth.validate(&login.email, &login.password).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            rate_limit::hit(&key, limit).await?;
            invalid!(email => "These credentials do not match our records.");
        }
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };

    // Unverified users CAN log in (S2-D11). Verification is enforced by
    // RequireVerifiedEmail on every authed page, not here: blocking login
    // would leave a newly registered user with no way to open their
    // verification link, since verifying requires an authenticated user.
    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}

pub async fn show_register(Query(query): Query<InviteToken>) -> laravel::Result<Page> {
    let invitation = if query.token.is_empty() {
        None
    } else {
        invite_actions::find_usable_by_token(&query.token).await?
    };

    let Some(invitation) = invitation else {
        return Ok(inertia::render(
            "auth/Register",
            props! { "invitation" => (), "token" => &query.token },
        ));
    };

    let Some(organization) = Organization::find(invitation.org_id).await? else {
        return Ok(inertia::render(
            "auth/Register",
            props! { "invitation" => (), "token" => &query.token },
        ));
    };

    Ok(inertia::render(
        "auth/Register",
        props! {
            "invitation" => props! {
                "email" => &invitation.email,
                "role" => &invitation.role,
                "organizationName" => &organization.name,
                "expiresAt" => &invitation.expires_at,
            },
            "token" => &query.token,
        },
    ))
}

pub async fn register(
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let Some(invitation) = invite_actions::find_usable_by_token(&form.invitation_token).await? else {
        invalid!(invitation_token => "This invitation is not valid.");
    };

    if invitation.email.to_lowercase() != form.email.to_lowercase() {
        invalid!(invitation_token => "This invitation is not valid.");
    }

    let user = db::transaction(async |_tx| {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: &form.password,
            org_id: Some(invitation.org_id),
            role: Some(invitation.role.clone()),
        })
        .await?;

        let mut invitation = invitation;
        update!(invitation { accepted_at: now() }).await?;

        Ok(user)
    })
    .await?;

    verification.send_link(&user).await?;

    Ok(redirect!(show_login).with(
        "status",
        "Your account is created. Check your inbox to verify your email, then sign in.",
    ))
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    if passwords.validate(&email, &token).await?.is_none() {
        return Ok(inertia::render("auth/ResetLinkExpired", props! {}));
    }

    Ok(inertia::render(
        "auth/ResetPassword",
        props! { "token" => token, "email" => email },
    ))
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}
