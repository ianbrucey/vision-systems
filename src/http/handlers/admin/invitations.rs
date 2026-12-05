use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::invitations as invite_actions;
use crate::actions::invitations::IssueInput;
use crate::mail::InvitationMail;
use crate::models::{Invitation, InvitationPolicy, Organization, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateInvitation {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(
        required,
        one_of("org_admin", "attorney", "paralegal", "outside_counsel", "viewer", "template_editor")
    )]
    role: String,
    #[serde(default)]
    matter_id: Option<Uuid>,
}

/// One row of the admin invitation list. The token hash is never included.
#[derive(Serialize)]
struct InvitationRow {
    id: Uuid,
    email: String,
    role: String,
    matter_id: Option<Uuid>,
    status: &'static str,
    expires_at: Timestamp,
    created_at: Timestamp,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(InvitationPolicy::view_any, ()).await?;

    let Some(org_id) = user.org_id else {
        return Ok(inertia::render(
            "admin/Invitations",
            props! {
                "invitations" => Vec::<InvitationRow>::new(),
                "roleOptions" => Invitation::ROLES,
                "orgName" => (),
            },
        ));
    };

    let organization = Organization::find(org_id).await?;
    let invitations = Invitation::query()
        .filter(Invitation::org_id.eq(org_id))
        .order_by(Invitation::created_at.desc())
        .get()
        .await?;

    let rows = invitations
        .into_iter()
        .map(|invitation| {
            let status = invitation.status();
            InvitationRow {
                id: invitation.id,
                email: invitation.email,
                role: invitation.role,
                matter_id: invitation.matter_id,
                status,
                expires_at: invitation.expires_at,
                created_at: invitation.created_at,
            }
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "admin/Invitations",
        props! {
            "invitations" => rows,
            "roleOptions" => Invitation::ROLES,
            "orgName" => organization.map(|organization| organization.name),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<CreateInvitation>) -> laravel::Result<Redirect> {
    user.authorize(InvitationPolicy::create, ()).await?;

    let Some(org_id) = user.org_id else {
        return Err(laravel::abort(404));
    };

    if org_id == Organization::system_id() {
        return Err(laravel::abort(404));
    }

    let organization = Organization::find(org_id).await?;
    let Some(organization) = organization else {
        return Err(laravel::abort(404));
    };

    let (invitation, token) = invite_actions::issue(IssueInput {
        org_id,
        email: form.email.clone(),
        role: form.role,
        matter_id: form.matter_id,
        invited_by: user.id,
    })
    .await?;

    let accept_url = route!(crate::http::handlers::invitations::show, token)?;

    mail::to(&form.email)
        .queue(InvitationMail::new(&invitation, &organization.name, accept_url.clone()))
        .await?;

    // The accept link is flashed exactly once; the plaintext token is never
    // logged and never stored.
    Ok(Redirect::back().with("invitationAcceptUrl", accept_url))
}

pub async fn destroy(user: Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    user.authorize(InvitationPolicy::delete, &invitation).await?;

    invite_actions::revoke(invitation).await?;

    Ok(Redirect::back().with("status", "Invitation revoked."))
}
