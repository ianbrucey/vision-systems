use app::models::{AuditEvent, Organization, Team, User};
use app::services::audit_logger::{AuditLogger, LogInput};
use laravel::testing::prelude::*;
use serde_json::json;

async fn make_org() -> laravel::Result<Organization> {
    Organization::factory().create().await
}

async fn make_admin(org: &Organization) -> laravel::Result<User> {
    User::factory().admin().in_org(org.id).create().await
}

async fn make_user(org: &Organization, role: &str) -> laravel::Result<User> {
    User::factory().with_role(role).in_org(org.id).create().await
}

#[laravel::test]
async fn an_org_admin_can_view_the_audit_log(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    app.post("/admin/teams")
        .acting_as(&admin)
        .form([("name", "Discovery")])
        .await
        .assert_redirect();

    app.get("/admin/audit-events")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("team.created")
        .assert_see("Discovery");
    Ok(())
}

#[laravel::test]
async fn a_non_admin_is_denied_and_the_denial_is_audited(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    app.get("/admin/audit-events")
        .acting_as(&user)
        .await
        .assert_not_found();

    let denials = AuditEvent::query()
        .filter(AuditEvent::event.eq("audit.view.denied"))
        .get()
        .await?;
    assert_eq!(denials.len(), 1);
    assert_eq!(denials[0].org_id, org.id);
    assert_eq!(denials[0].actor_id, Some(user.id));
    Ok(())
}

#[laravel::test]
async fn the_event_filter_narrows_the_log(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    app.post("/admin/teams")
        .acting_as(&admin)
        .form([("name", "Discovery")])
        .await
        .assert_redirect();
    let team = Team::query()
        .filter(Team::name.eq("Discovery"))
        .first()
        .await?
        .expect("the team was created");
    app.patch(format!("/admin/teams/{}", team.id))
        .acting_as(&admin)
        .form([("name", "Discovery II")])
        .await
        .assert_redirect();

    app.get("/admin/audit-events?event=team.created")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Discovery")
        .assert_dont_see("Discovery II");

    app.get("/admin/audit-events?event=team.updated")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Discovery II");
    Ok(())
}

#[laravel::test]
async fn the_actor_filter_narrows_by_email(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin_a = make_admin(&org).await?;
    let admin_b = make_admin(&org).await?;
    AuditLogger::log(
        LogInput::new("team.created", json!({"team_name": "Alpha"})).actor(&admin_a),
    )
    .await?;
    AuditLogger::log(
        LogInput::new("team.created", json!({"team_name": "Beta"})).actor(&admin_b),
    )
    .await?;

    let local_part = admin_b.email.split('@').next().unwrap();
    app.get(format!("/admin/audit-events?actor={local_part}"))
        .acting_as(&admin_a)
        .await
        .assert_ok()
        .assert_see("Beta")
        .assert_dont_see("Alpha");
    Ok(())
}

#[laravel::test]
async fn system_org_events_do_not_leak_into_an_orgs_log(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    AuditLogger::log(LogInput::new("auth.login.failed", json!({}))).await?;

    app.get("/admin/audit-events")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_dont_see("auth.login.failed");
    Ok(())
}

#[laravel::test]
async fn the_log_paginates_at_twenty_five(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    for number in 1..=26 {
        AuditLogger::log(
            LogInput::new(
                "team.created",
                json!({"team_name": format!("Team-{number:02}")}),
            )
            .actor(&admin),
        )
        .await?;
    }

    // Newest first: page 1 holds Team-26 down to Team-02.
    app.get("/admin/audit-events")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Team-26")
        .assert_dont_see("Team-01");

    app.get("/admin/audit-events?page=2")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Team-01")
        .assert_dont_see("Team-26");
    Ok(())
}
