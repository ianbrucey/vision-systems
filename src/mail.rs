use laravel::mail::Mailable;
use laravel::time::Dates;

use crate::models::Invitation;

/// Mailed to a new invitee. Renders `resources/views/mail/invitation-mail.html`.
#[derive(Mailable)]
#[mail(subject = "You are invited to Vision Systems")]
pub struct InvitationMail {
    pub email: String,
    pub organization_name: String,
    pub role: String,
    pub accept_url: String,
    pub expires_at: String,
}

impl InvitationMail {
    pub fn new(invitation: &Invitation, organization_name: &str, accept_url: String) -> Self {
        Self {
            email: invitation.email.clone(),
            organization_name: organization_name.to_string(),
            role: invitation.role.clone(),
            accept_url,
            expires_at: invitation.expires_at.format("%B %-d, %Y"),
        }
    }
}
