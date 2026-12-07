use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::invitations as invite_actions;
use crate::http::handlers::dashboard;
use crate::models::{Organization, User};

pub async fn show(Params(token): Params<String>, auth: Auth<User>) -> laravel::Result<Page> {
    let Some(invitation) = invite_actions::find_usable_by_token(&token).await? else {
        return Err(laravel::abort(404));
    };

    let Some(organization) = Organization::find(invitation.org_id).await? else {
        return Err(laravel::abort(404));
    };

    let signed_in = auth.user().await?;
    let is_signed_in_as_invitee = signed_in
        .as_ref()
        .is_some_and(|user| user.email.to_lowercase() == invitation.email.to_lowercase());

    Ok(inertia::render(
        "Invitations/Show",
        props! {
            "invitation" => props! {
                "email" => &invitation.email,
                "role" => &invitation.role,
                "organizationName" => &organization.name,
                "expiresAt" => &invitation.expires_at,
            },
            "token" => &token,
            "isSignedInAsInvitee" => is_signed_in_as_invitee,
        },
    ))
}

pub async fn accept(auth: Auth<User>, Params(token): Params<String>) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        return Ok(Redirect::to("/login"));
    };

    let Some(invitation) = invite_actions::find_usable_by_token(&token).await? else {
        invalid!(invitation_token => "This invitation is not valid.");
    };

    if invitation.email.to_lowercase() != user.email.to_lowercase() {
        invalid!(invitation_token => "This invitation is not valid.");
    }

    let user = invite_actions::accept(invitation, user).await?;

    // Sign in again so the session carries the user's new org and role.
    auth.login(&user).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
