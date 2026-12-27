use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Team;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// The organization the user belongs to. One org per user (014-D02).
    /// Nullable only because the scaffold's existing rows have none; every
    /// user created through registration or setup has one.
    pub org_id: Option<Uuid>,
    /// One of the old app's role names; `org_admin` administers the org.
    pub role: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub teams: BelongsToMany<Team>,
}

impl User {
    /// True when this user administers their own organization.
    pub fn is_org_admin(&self) -> bool {
        self.role.as_deref() == Some("org_admin")
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn in_org(self, org_id: Uuid) -> Self {
        self.state(move |user, _| user.org_id(Some(org_id)))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Some("org_admin".to_string())))
    }

    pub fn with_role(self, role: &str) -> Self {
        let role = role.to_string();
        self.state(move |user, _| user.role(Some(role.clone())))
    }
}
