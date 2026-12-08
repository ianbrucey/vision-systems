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
use crate::http::handlers::audit;
use crate::http::handlers::dashboard;
use crate::models::{Organization, User};
use crate::services::audit_logger::{AuditLogger, LogInput};
use serde_json::json;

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
            // The actor is the matched user when the email exists, else
            // none with the System org (S3-D06).
            let matched =
                User::first_where(User::email.eq(login.email.to_lowercase())).await?;
            AuditLogger::log(
                LogInput::new(
                    "auth.login.failed",
                    audit::with_request(
                        login.request(),
                        json!({"email": login.email.to_lowercase()}),
                    ),
                )
                .actor_opt(matched.as_ref()),
            )
            .await?;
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

    AuditLogger::log(
        LogInput::new(
            "auth.login",
            audit::with_request(login.request(), json!({"email": user.email})),
        )
        .actor(&user),
    )
    .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    let signed_in = auth.user().await?;
    auth.logout().await?;

    AuditLogger::log(
        LogInput::new("auth.logout", audit::with_request(&request, json!({})))
            .actor_opt(signed_in.as_ref()),
    )
    .await?;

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
    form: ValidRequest<Register>,
) -> laravel::Result<Redirect> {
    let Some(invitation) = invite_actions::find_usable_by_token(&form.invitation_token).await? else {
        invalid!(invitation_token => "This invitation is not valid.");
    };

    if invitation.email.to_lowercase() != form.email.to_lowercase() {
        invalid!(invitation_token => "This invitation is not valid.");
    }

    let invitation_id = invitation.id;
    let invitation_email = invitation.email.clone();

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

    AuditLogger::log(
        LogInput::new(
            "user.registered",
            audit::with_request(
                form.request(),
                json!({"email": user.email, "org_id": user.org_id}),
            ),
        )
        .actor(&user),
    )
    .await?;
    AuditLogger::log(
        LogInput::new(
            "invitation.accepted",
            audit::with_request(
                form.request(),
                json!({"invitation_id": invitation_id, "email": invitation_email}),
            ),
        )
        .actor(&user)
        .auditable("Invitation", invitation_id),
    )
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
    form: ValidRequest<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    let matched = User::first_where(User::email.eq(form.email.to_lowercase())).await?;
    AuditLogger::log(
        LogInput::new(
            "auth.password.reset",
            audit::with_request(form.request(), json!({"email": form.email.to_lowercase()})),
        )
        .actor_opt(matched.as_ref()),
    )
    .await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}
