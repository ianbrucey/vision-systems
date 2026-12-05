use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Organization {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    #[default]
    pub settings: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
