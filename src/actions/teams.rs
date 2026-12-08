//! Team domain logic: create, rename, delete, membership.
//!
//! Authorization lives in `TeamPolicy`; handlers check it before calling
//! here. Auditing lives in the handlers too, next to the request context.

use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::models::{Team, User};

/// Create a team in an org. Callers must check the name is not already
/// taken in the org (see [`name_taken`]) so a duplicate fails validation
/// instead of hitting the unique index.
pub async fn create_team(org_id: Uuid, name: String) -> laravel::Result<Team> {
    create!(Team {
        org_id: org_id,
        name: name,
    })
    .await
}

/// True when a team with this name already exists in the org, ignoring the
/// team with `except_id` when renaming.
pub async fn name_taken(
    org_id: Uuid,
    name: &str,
    except_id: Option<Uuid>,
) -> laravel::Result<bool> {
    let mut query = Team::query().filter(Team::org_id.eq(org_id));
    query = query.filter(Team::name.eq(name));
    if let Some(id) = except_id {
        query = query.filter(Team::id.ne(id));
    }
    query.exists().await
}

pub async fn rename_team(mut team: Team, name: String) -> laravel::Result<Team> {
    update!(team { name: name }).await?;
    Ok(team)
}

pub async fn delete_team(team: Team) -> laravel::Result<()> {
    team.delete().await?;
    Ok(())
}

/// Add a user to a team. Returns true when a membership was created,
/// false when the user was already a member (idempotent no-op).
pub async fn add_member(team: &Team, user: &User) -> laravel::Result<bool> {
    let already = team
        .members()
        .query()
        .filter(User::id.eq(user.id))
        .first()
        .await?
        .is_some();
    if already {
        return Ok(false);
    }
    team.members().attach(user).await?;
    Ok(true)
}

/// Remove a user from a team. Returns true when a membership was removed,
/// false when the user was not a member (idempotent no-op).
pub async fn remove_member(team: &Team, user: &User) -> laravel::Result<bool> {
    let removed = team.members().detach(user).await?;
    Ok(removed > 0)
}
