use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::json;

use crate::actions::invitations as invite_actions;
use crate::actions::invitations::IssueInput;
use crate::http::handlers::audit;
use crate::mail::InvitationMail;
use crate::models::{Invitation, InvitationPolicy, Organization, User};
use crate::services::audit_logger::{AuditLogger, LogInput};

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

pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    audit::deny_if_forbidden(
        &user,
        user.can(InvitationPolicy::view_any, ()).await?,
        "invitation.view.denied",
        &request,
    )
    .await?;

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

pub async fn store(user: Authenticated<User>, form: ValidRequest<CreateInvitation>) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(InvitationPolicy::create, ()).await?,
        "invitation.create.denied",
        form.request(),
    )
    .await?;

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
        role: form.role.clone(),
        matter_id: form.matter_id,
        invited_by: user.id,
    })
    .await?;

    let accept_url = route!(crate::http::handlers::invitations::show, token)?;

    mail::to(&form.email)
        .queue(InvitationMail::new(&invitation, &organization.name, accept_url.clone()))
        .await?;

    AuditLogger::log(
        LogInput::new(
            "invitation.created",
            audit::with_request(
                form.request(),
                json!({"invitation_id": invitation.id, "email": invitation.email, "role": invitation.role}),
            ),
        )
        .actor(&user)
        .auditable("Invitation", invitation.id),
    )
    .await?;

    // The accept link is flashed exactly once; the plaintext token is never
    // logged and never stored.
    Ok(Redirect::back().with("invitationAcceptUrl", accept_url))
}

pub async fn destroy(
    user: Authenticated<User>,
    invitation: Invitation,
    request: Request,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(InvitationPolicy::delete, &invitation).await?,
        "invitation.delete.denied",
        &request,
    )
    .await?;

    let invitation_id = invitation.id;
    let invitation_email = invitation.email.clone();
    invite_actions::revoke(invitation).await?;

    AuditLogger::log(
        LogInput::new(
            "invitation.revoked",
            audit::with_request(
                &request,
                json!({"invitation_id": invitation_id, "email": invitation_email}),
            ),
        )
        .actor(&user)
        .auditable("Invitation", invitation_id),
    )
    .await?;

    Ok(Redirect::back().with("status", "Invitation revoked."))
}
