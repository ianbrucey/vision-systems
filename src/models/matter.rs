use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Document, Organization, StoredFile, User};
use crate::services::capabilities;

/// The central object (blueprint §4): every document, and later every
/// deadline, share, and draft, belongs to exactly one matter, and the
/// matter is the authorization boundary.
#[model]
pub struct Matter {
    pub id: Uuid,
    pub org_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub lifecycle_state: String,
    #[default]
    pub classification: String,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[has_many]
    pub documents: HasMany<Document>,
    #[has_many]
    pub files: HasMany<StoredFile>,
}

/// One explicit grant of matter access to one user (004 C3). Team grants
/// are deferred in this feature.
#[model]
pub struct MatterGrant {
    pub id: Uuid,
    pub matter_id: Uuid,
    pub user_id: u64,
    pub granted_by: u64,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "matter_id")]
    pub matter: BelongsTo<Matter>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

#[factory(Matter)]
pub struct MatterFactory;

impl MatterFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Matter> {
        use rand::Rng;
        let suffix: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(6)
            .map(char::from)
            .collect();
        create!(Matter {
            organization: Organization::factory(),
            creator: User::factory(),
            title: format!("Matter-{suffix}"),
        })
    }

    pub fn in_org(self, org_id: Uuid) -> Self {
        self.state(move |matter, _| matter.org_id(org_id))
    }

    pub fn created_by(self, user_id: u64) -> Self {
        self.state(move |matter, _| matter.created_by(user_id))
    }
}

pub struct MatterPolicy;

#[policy]
impl MatterPolicy {
    /// Creating a matter needs the org capability (brief C1). Denied
    /// access returns 404, never 403.
    pub fn create(user: &User) -> Access {
        if capabilities::user_has_capability(user, "org.matters.create") {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    /// Read access: same org, and either org_admin, the creator, or an
    /// explicit grant. Cross-org is always denied.
    pub async fn view(user: &User, matter: &Matter) -> laravel::Result<Access> {
        Ok(if can_read(user, matter).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    /// Upload, correct, and retry need a write role with read access
    /// (brief role table); viewer and outside_counsel never write.
    pub async fn write(user: &User, matter: &Matter) -> laravel::Result<Access> {
        let role = user.role.as_deref().unwrap_or_default();
        let writable = matches!(role, "org_admin" | "attorney" | "paralegal");
        Ok(if writable && can_read(user, matter).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    /// Managing people: the creator, or an org_admin in the matter's org.
    pub fn manage_people(user: &User, matter: &Matter) -> Access {
        let is_admin = user.role.as_deref() == Some("org_admin") && user.org_id == Some(matter.org_id);
        if is_admin || matter.created_by == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

async fn can_read(user: &User, matter: &Matter) -> laravel::Result<bool> {
    if user.org_id != Some(matter.org_id) {
        return Ok(false);
    }
    if user.role.as_deref() == Some("org_admin") || matter.created_by == user.id {
        return Ok(true);
    }
    let grants = MatterGrant::query()
        .filter(MatterGrant::matter_id.eq(matter.id))
        .filter(MatterGrant::user_id.eq(user.id))
        .get()
        .await?;
    Ok(!grants.is_empty())
}
