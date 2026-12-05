use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::now;
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::models::{Organization, User};

/// An invitation to join an organization. Mirrors the old app's model:
/// seven-day single-use invitations, only the SHA-256 hash of the token is
/// stored, the plaintext token is shown once on create and mailed, and
/// acceptance is bound to the invitee's email.
#[model]
pub struct Invitation {
    pub id: Uuid,
    pub org_id: Uuid,
    pub email: String,
    #[serde(skip)]
    pub token_hash: String,
    pub role: String,
    pub matter_id: Option<Uuid>,
    pub invited_by: u64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "invited_by")]
    pub inviter: BelongsTo<User>,
}

impl Invitation {
    /// Role names carried over from the old app's permission matrix.
    pub const ROLES: &[&str] = &[
        "org_admin",
        "attorney",
        "paralegal",
        "outside_counsel",
        "viewer",
        "template_editor",
    ];

    /// The role that may administer an organization.
    pub const ADMIN_ROLE: &str = "org_admin";

    /// Invitations live for seven days, as in the old app.
    pub const TTL_DAYS: i64 = 7;

    /// True when the invitation can still be accepted: not expired, not
    /// revoked, and not already accepted.
    pub fn is_usable(&self) -> bool {
        !self.expires_at.is_past() && self.accepted_at.is_none() && self.revoked_at.is_none()
    }

    /// Human-readable status for the admin list. Never reveals the token.
    pub fn status(&self) -> &'static str {
        if self.accepted_at.is_some() {
            "accepted"
        } else if self.revoked_at.is_some() {
            "revoked"
        } else if self.expires_at.is_past() {
            "expired"
        } else {
            "pending"
        }
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            organization: Organization::factory(),
            email: fake.unique().email(),
            token_hash: "factory-token-hash",
            role: "attorney",
            matter_id: None,
            inviter: User::factory(),
            expires_at: now().plus(Invitation::TTL_DAYS.days()),
            accepted_at: None,
            revoked_at: None,
        })
    }

    pub fn expired(self) -> Self {
        self.state(|invitation, _| invitation.expires_at(now().minus(1.days())))
    }

    pub fn revoked(self) -> Self {
        self.state(|invitation, _| invitation.revoked_at(now()))
    }

    pub fn accepted(self) -> Self {
        self.state(|invitation, _| invitation.accepted_at(now()))
    }
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    /// Only an org admin may list or create invitations. Denied as 404 so
    /// the admin area's existence is not leaked to other users.
    pub fn view_any(user: &User) -> Access {
        if user.is_org_admin() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.is_org_admin() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    /// Only an org admin of the invitation's own org may revoke it.
    pub fn delete(user: &User, invitation: &Invitation) -> Access {
        if user.is_org_admin() && user.org_id == Some(invitation.org_id) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
