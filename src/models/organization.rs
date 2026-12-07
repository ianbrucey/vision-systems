use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{AuditEvent, Team, User};

#[model]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    #[default]
    pub settings: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "org_id")]
    pub teams: HasMany<Team>,
    #[has_many(foreign_key = "org_id")]
    pub audit_events: HasMany<AuditEvent>,
}

impl Organization {
    /// The System organization owns audit events no real organization can be
    /// attributed to. It is never listed and never assignable to users or
    /// invitations.
    pub const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000000";

    pub fn system_id() -> Uuid {
        Uuid::parse_str(Self::SYSTEM_ID).expect("the System organization id is a valid UUID")
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Organization> {
        use rand::Rng;
        let suffix: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(8)
            .map(char::from)
            .collect();
        create!(Organization {
            name: "Acme Law",
            slug: format!("acme-law-{suffix}").to_lowercase(),
            settings: serde_json::json!({}),
        })
    }
}

pub struct OrganizationPolicy;

#[policy]
impl OrganizationPolicy {
    /// A user may view their own organization, never the System org.
    /// Denied access returns 404, never 403 (S2-D11).
    pub fn view(user: &User, organization: &Organization) -> Access {
        if organization.id != Organization::system_id()
            && user.org_id == Some(organization.id)
        {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
