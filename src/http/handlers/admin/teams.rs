use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::json;

use crate::actions::teams as team_actions;
use crate::http::handlers::audit;
use crate::models::{Organization, Team, TeamPolicy, User};
use crate::services::audit_logger::{AuditLogger, LogInput};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateTeam {
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTeam {
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddMember {
    #[validate(required, exists(User::id))]
    user_id: u64,
}

#[derive(Serialize)]
struct TeamRow {
    id: Uuid,
    name: String,
    member_count: u64,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct MemberRow {
    id: u64,
    name: String,
    email: String,
    role: Option<String>,
}

pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::view_any, ()).await?,
        "team.view.denied",
        &request,
    )
    .await?;

    let org_id = audit::org_or_404(user.org_id)?;
    let organization = Organization::find(org_id).await?;

    let teams = Team::query()
        .filter(Team::org_id.eq(org_id))
        .order_by(Team::name)
        .get()
        .await?;

    let mut rows = Vec::with_capacity(teams.len());
    for team in teams {
        let member_count = team.members().count().await?;
        rows.push(TeamRow {
            id: team.id,
            name: team.name,
            member_count,
            created_at: team.created_at,
        });
    }

    Ok(inertia::render(
        "admin/Teams",
        props! {
            "teams" => rows,
            "orgName" => organization.map(|organization| organization.name),
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    form: ValidRequest<CreateTeam>,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::create, ()).await?,
        "team.manage.denied",
        form.request(),
    )
    .await?;

    let org_id = audit::org_or_404(user.org_id)?;

    if team_actions::name_taken(org_id, &form.name, None).await? {
        invalid!(name => "A team with that name already exists in this organization.");
    }

    let team = team_actions::create_team(org_id, form.name.clone()).await?;

    AuditLogger::log(
        LogInput::new(
            "team.created",
            audit::with_request(
                form.request(),
                json!({"team_id": team.id, "team_name": team.name}),
            ),
        )
        .actor(&user)
        .auditable("Team", team.id),
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Team {} created.", team.name)))
}

pub async fn show(user: Authenticated<User>, team: Team, request: Request) -> laravel::Result<Page> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::view, &team).await?,
        "team.view.denied",
        &request,
    )
    .await?;

    let members = team
        .members()
        .query()
        .order_by(User::name)
        .get()
        .await?;

    let member_rows = members
        .into_iter()
        .map(|member| MemberRow {
            id: member.id,
            name: member.name,
            email: member.email,
            role: member.role,
        })
        .collect::<Vec<_>>();

    // Candidates for the add-member select: same-org users not already in
    // the team.
    let member_ids: Vec<u64> = member_rows.iter().map(|member| member.id).collect();
    let mut candidates = User::query()
        .filter(User::org_id.eq(team.org_id))
        .order_by(User::name)
        .get()
        .await?;
    candidates.retain(|candidate| !member_ids.contains(&candidate.id));

    let candidate_rows = candidates
        .into_iter()
        .map(|candidate| MemberRow {
            id: candidate.id,
            name: candidate.name,
            email: candidate.email,
            role: candidate.role,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "admin/TeamDetail",
        props! {
            "team" => props! {
                "id" => team.id,
                "name" => team.name,
            },
            "members" => member_rows,
            "candidates" => candidate_rows,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    team: Team,
    form: ValidRequest<UpdateTeam>,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::update, &team).await?,
        "team.manage.denied",
        form.request(),
    )
    .await?;

    if team_actions::name_taken(team.org_id, &form.name, Some(team.id)).await? {
        invalid!(name => "A team with that name already exists in this organization.");
    }

    let old_name = team.name.clone();
    let team = team_actions::rename_team(team, form.name.clone()).await?;

    AuditLogger::log(
        LogInput::new(
            "team.updated",
            audit::with_request(
                form.request(),
                json!({"team_id": team.id, "old_name": old_name, "new_name": team.name}),
            ),
        )
        .actor(&user)
        .auditable("Team", team.id),
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Team renamed to {}.", team.name)))
}

pub async fn destroy(
    user: Authenticated<User>,
    team: Team,
    request: Request,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::delete, &team).await?,
        "team.manage.denied",
        &request,
    )
    .await?;

    let team_id = team.id;
    let team_name = team.name.clone();
    team_actions::delete_team(team).await?;

    AuditLogger::log(
        LogInput::new(
            "team.deleted",
            audit::with_request(
                &request,
                json!({"team_id": team_id, "team_name": team_name}),
            ),
        )
        .actor(&user)
        .auditable("Team", team_id),
    )
    .await?;

    Ok(redirect!(index).with("status", format!("Team {team_name} deleted.")))
}

pub async fn add_member(
    user: Authenticated<User>,
    team: Team,
    form: ValidRequest<AddMember>,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &user,
        user.can(TeamPolicy::update_members, &team).await?,
        "team.manage.denied",
        form.request(),
    )
    .await?;

    let Some(member) = User::find(form.user_id).await? else {
        return Err(laravel::abort(404));
    };

    if member.org_id != Some(team.org_id) {
        invalid!(user_id => "Only members of this organization can join the team.");
    }

    let added = team_actions::add_member(&team, &member).await?;

    if added {
        AuditLogger::log(
            LogInput::new(
                "team.membership.added",
                audit::with_request(
                    form.request(),
                    json!({"team_id": team.id, "team_name": team.name, "user_id": member.id, "user_email": member.email}),
                ),
            )
            .actor(&user)
            .auditable("Team", team.id),
        )
        .await?;
        Ok(Redirect::back().with("status", format!("{} added to {}.", member.name, team.name)))
    } else {
        Ok(Redirect::back().with("status", format!("{} is already a member of {}.", member.name, team.name)))
    }
}

pub async fn remove_member(
    admin: Authenticated<User>,
    team: Team,
    user: User,
    request: Request,
) -> laravel::Result<Redirect> {
    audit::deny_if_forbidden(
        &admin,
        admin.can(TeamPolicy::update_members, &team).await?,
        "team.manage.denied",
        &request,
    )
    .await?;

    let removed = team_actions::remove_member(&team, &user).await?;

    if removed {
        AuditLogger::log(
            LogInput::new(
                "team.membership.removed",
                audit::with_request(
                    &request,
                    json!({"team_id": team.id, "team_name": team.name, "user_id": user.id, "user_email": user.email}),
                ),
            )
            .actor(&admin)
            .auditable("Team", team.id),
        )
        .await?;
    }

    Ok(Redirect::back().with("status", format!("{} removed from {}.", user.name, team.name)))
}
