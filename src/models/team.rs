use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Organization, User};
use crate::services::capabilities;

/// A team inside an organization: name + org + members, no team roles,
/// no hierarchy, no settings (S3-D01, 001-D01).
#[model]
pub struct Team {
    pub id: Uuid,
    pub org_id: Uuid,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to_many]
    pub members: BelongsToMany<User>,
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Team> {
        use rand::Rng;
        let suffix: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(6)
            .map(char::from)
            .collect();
        create!(Team {
            organization: Organization::factory(),
            name: format!("Team-{suffix}"),
        })
    }

    pub fn in_org(self, org_id: Uuid) -> Self {
        self.state(move |team, _| team.org_id(org_id))
    }
}

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    /// Every team ability requires `org.users.manage` in the caller's org
    /// (S3-D03). Record abilities additionally require the same org.
    /// Denied access returns 404, never 403 (S2-D11).
    pub fn view_any(user: &User) -> Access {
        allow_if_manage(user)
    }

    pub fn create(user: &User) -> Access {
        allow_if_manage(user)
    }

    pub fn view(user: &User, team: &Team) -> Access {
        allow_if_manage_in_org(user, team)
    }

    pub fn update(user: &User, team: &Team) -> Access {
        allow_if_manage_in_org(user, team)
    }

    pub fn update_members(user: &User, team: &Team) -> Access {
        allow_if_manage_in_org(user, team)
    }

    pub fn delete(user: &User, team: &Team) -> Access {
        allow_if_manage_in_org(user, team)
    }
}

fn allow_if_manage(user: &User) -> Access {
    if capabilities::user_has_capability(user, "org.users.manage") {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}

fn allow_if_manage_in_org(user: &User, team: &Team) -> Access {
    if user.org_id == Some(team.org_id) {
        allow_if_manage(user)
    } else {
        Access::deny_as_not_found()
    }
}
