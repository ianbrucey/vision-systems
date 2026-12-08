use app::models::{AuditEvent, Organization, Team, User};
use laravel::testing::prelude::*;

async fn make_org() -> laravel::Result<Organization> {
    Organization::factory().create().await
}

async fn make_admin(org: &Organization) -> laravel::Result<User> {
    User::factory().admin().in_org(org.id).create().await
}

async fn make_user(org: &Organization, role: &str) -> laravel::Result<User> {
    User::factory().with_role(role).in_org(org.id).create().await
}

async fn make_team(org: &Organization, name: &str) -> laravel::Result<Team> {
    app::actions::teams::create_team(org.id, name.to_string()).await
}

async fn audit_events_named(event: &str) -> laravel::Result<Vec<AuditEvent>> {
    AuditEvent::query()
        .filter(AuditEvent::event.eq(event))
        .order_by(AuditEvent::created_at)
        .get()
        .await
}

#[laravel::test]
async fn an_org_admin_can_create_and_list_teams(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    app.get("/admin/teams").acting_as(&admin).await.assert_ok();

    app.post("/admin/teams")
        .acting_as(&admin)
        .from("/admin/teams")
        .form([("name", "Discovery")])
        .await
        .assert_redirect()
        .assert_session_where::<String>("status", |status| status.contains("Discovery"));

    let team = Team::query()
        .filter(Team::name.eq("Discovery"))
        .first()
        .await?
        .expect("the team was created");
    assert_eq!(team.org_id, org.id);

    let events = audit_events_named("team.created").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].org_id, org.id);
    assert_eq!(events[0].actor_id, Some(admin.id));
    assert_eq!(events[0].auditable_type.as_deref(), Some("Team"));
    assert_eq!(events[0].auditable_id, Some(team.id));
    assert_eq!(events[0].payload["team_name"], "Discovery");

    app.get("/admin/teams")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Discovery");

    Ok(())
}

#[laravel::test]
async fn a_duplicate_team_name_fails_validation_in_the_same_org(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    make_team(&org, "Discovery").await?;

    app.post("/admin/teams")
        .acting_as(&admin)
        .from("/admin/teams")
        .form([("name", "Discovery")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    assert_eq!(Team::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_same_team_name_is_fine_in_another_org(app: Application) -> laravel::Result<()> {
    let org_a = make_org().await?;
    let org_b = make_org().await?;
    let admin_b = make_admin(&org_b).await?;
    make_team(&org_a, "Discovery").await?;

    app.post("/admin/teams")
        .acting_as(&admin_b)
        .from("/admin/teams")
        .form([("name", "Discovery")])
        .await
        .assert_redirect();

    assert_eq!(Team::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn a_non_admin_cannot_reach_teams(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    app.get("/admin/teams").acting_as(&user).await.assert_not_found();
    app.post("/admin/teams")
        .acting_as(&user)
        .form([("name", "Discovery")])
        .await
        .assert_not_found();
    assert_eq!(Team::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_reach_another_orgs_team(app: Application) -> laravel::Result<()> {
    let org_a = make_org().await?;
    let org_b = make_org().await?;
    let admin_b = make_admin(&org_b).await?;
    let team = make_team(&org_a, "Discovery").await?;

    app.get(format!("/admin/teams/{}", team.id))
        .acting_as(&admin_b)
        .await
        .assert_not_found();
    app.patch(format!("/admin/teams/{}", team.id))
        .acting_as(&admin_b)
        .form([("name", "Renamed")])
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn an_org_admin_can_rename_a_team(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let team = make_team(&org, "Discovery").await?;

    app.patch(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", team.id))
        .form([("name", "Discovery II")])
        .await
        .assert_redirect();

    let renamed = Team::find(team.id)
        .await?
        .expect("the team still exists");
    assert_eq!(renamed.name, "Discovery II");

    let events = audit_events_named("team.updated").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].payload["old_name"], "Discovery");
    assert_eq!(events[0].payload["new_name"], "Discovery II");
    Ok(())
}

#[laravel::test]
async fn renaming_to_a_taken_name_fails_validation(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let first = make_team(&org, "Discovery").await?;
    make_team(&org, "Depositions").await?;

    app.patch(format!("/admin/teams/{}", first.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", first.id))
        .form([("name", "Depositions")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    let unchanged = Team::find(first.id).await?.expect("the team still exists");
    assert_eq!(unchanged.name, "Discovery");
    Ok(())
}

#[laravel::test]
async fn an_org_admin_can_add_and_remove_members(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let member = make_user(&org, "attorney").await?;
    let team = make_team(&org, "Discovery").await?;

    app.post(format!("/admin/teams/{}/members", team.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", team.id))
        .form([("user_id", member.id.to_string())])
        .await
        .assert_redirect();

    let team = Team::find(team.id).await?.expect("the team still exists");
    assert_eq!(team.members().count().await?, 1);
    assert_eq!(audit_events_named("team.membership.added").await?.len(), 1);

    // Adding the same member again is an idempotent no-op.
    app.post(format!("/admin/teams/{}/members", team.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", team.id))
        .form([("user_id", member.id.to_string())])
        .await
        .assert_redirect();
    assert_eq!(team.members().count().await?, 1);
    assert_eq!(audit_events_named("team.membership.added").await?.len(), 1);

    app.delete(format!("/admin/teams/{}/members/{}", team.id, member.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(team.members().count().await?, 0);
    assert_eq!(audit_events_named("team.membership.removed").await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_member_from_another_org_cannot_be_added(app: Application) -> laravel::Result<()> {
    let org_a = make_org().await?;
    let org_b = make_org().await?;
    let admin = make_admin(&org_a).await?;
    let outsider = make_user(&org_b, "attorney").await?;
    let team = make_team(&org_a, "Discovery").await?;

    app.post(format!("/admin/teams/{}/members", team.id))
        .acting_as(&admin)
        .from(&format!("/admin/teams/{}", team.id))
        .form([("user_id", outsider.id.to_string())])
        .await
        .assert_redirect_back_with_errors(&["user_id"]);

    assert_eq!(team.members().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn deleting_a_team_removes_its_memberships(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let member = make_user(&org, "attorney").await?;
    let team = make_team(&org, "Discovery").await?;

    app.post(format!("/admin/teams/{}/members", team.id))
        .acting_as(&admin)
        .form([("user_id", member.id.to_string())])
        .await
        .assert_redirect();
    assert_eq!(team.members().count().await?, 1);

    app.delete(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert!(Team::find(team.id).await?.is_none());
    let member = User::find(member.id).await?.expect("the user still exists");
    assert_eq!(member.teams().count().await?, 0);

    let events = audit_events_named("team.deleted").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].payload["team_name"], "Discovery");
    Ok(())
}
