use app::actions::invitations as invite_actions;
use app::actions::invitations::IssueInput;
use app::models::{AuditEvent, Invitation, Organization, User};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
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

async fn issue_invitation(org: &Organization, admin: &User, email: &str) -> laravel::Result<(Invitation, String)> {
    invite_actions::issue(IssueInput {
        org_id: org.id,
        email: email.to_string(),
        role: "attorney".to_string(),
        matter_id: None,
        invited_by: admin.id,
    })
    .await
}

async fn events_named(event: &str) -> laravel::Result<Vec<AuditEvent>> {
    AuditEvent::query()
        .filter(AuditEvent::event.eq(event))
        .get()
        .await
}

fn extract_href(html: &str, needle: &str) -> String {
    let start = html.find(needle).expect("the email contains the link");
    let href_start = html[..start].rfind("href=\"").expect("the link is an anchor href");
    let url_start = href_start + "href=\"".len();
    let url_end = html[url_start..].find('"').expect("the href closes") + url_start;
    html[url_start..url_end].replace("&amp;", "&")
}

#[laravel::test]
async fn a_successful_login_writes_auth_login(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    let events = events_named("auth.login").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);
    assert_eq!(events[0].payload["email"], user.email);
    Ok(())
}

#[laravel::test]
async fn a_failed_login_writes_auth_login_failed(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    // Wrong password for a real account: the actor is the matched user.
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrongpassword")])
        .await
        .assert_invalid(&["email"]);

    let events = events_named("auth.login.failed").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);

    // Unknown email: no actor, System org.
    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "wrongpassword")])
        .await
        .assert_invalid(&["email"]);

    let events = events_named("auth.login.failed").await?;
    assert_eq!(events.len(), 2);
    assert_eq!(events[1].actor_id, None);
    assert_eq!(events[1].org_id, Organization::system_id());
    Ok(())
}

#[laravel::test]
async fn a_logout_writes_auth_logout(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/");

    let events = events_named("auth.logout").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);
    Ok(())
}

#[laravel::test]
async fn registration_writes_user_registered_and_invitation_accepted(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (_invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    let _mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Ivy Invitee"),
            ("email", "invitee@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("invitation_token", token.as_str()),
        ])
        .await
        .assert_redirect_to("/login");

    let registered = events_named("user.registered").await?;
    assert_eq!(registered.len(), 1);
    assert_eq!(registered[0].payload["email"], "invitee@example.com");

    let accepted = events_named("invitation.accepted").await?;
    assert_eq!(accepted.len(), 1);
    assert_eq!(accepted[0].auditable_type.as_deref(), Some("Invitation"));
    Ok(())
}

#[laravel::test]
async fn a_password_reset_writes_auth_password_reset(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let queued = mail.queued::<ResetPasswordEmail>();
    assert_eq!(queued.len(), 1);
    let url = extract_href(queued[0].html().unwrap(), "/reset-password/");
    let token = url
        .split("/reset-password/")
        .nth(1)
        .expect("the reset url carries a token")
        .split('?')
        .next()
        .expect("the token ends at the query string");

    app.post("/reset-password")
        .form([
            ("token", token),
            ("email", user.email.as_str()),
            ("password", "newpassword123"),
            ("password_confirmation", "newpassword123"),
        ])
        .await
        .assert_redirect_to("/login");

    let events = events_named("auth.password.reset").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);
    Ok(())
}

#[laravel::test]
async fn email_verification_writes_auth_email_verified(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = User::factory()
        .unverified()
        .with_role("attorney")
        .in_org(org.id)
        .create()
        .await?;

    let mail = mail::fake();

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let queued = mail.queued::<VerificationEmail>();
    assert_eq!(queued.len(), 1);
    let url = extract_href(queued[0].html().unwrap(), "/verify-email/");

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);

    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/dashboard");

    let events = events_named("auth.email.verified").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);
    Ok(())
}

#[laravel::test]
async fn accepting_an_invitation_writes_invitation_accepted(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let user = create!(User {
        name: "No Org Yet",
        email: "invitee@example.com",
        email_verified_at: laravel::now(),
        password: "password",
        org_id: None::<laravel::str::Uuid>,
        role: None::<String>,
    })
    .await?;
    let (invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    let events = events_named("invitation.accepted").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(user.id));
    assert_eq!(events[0].org_id, org.id);
    assert_eq!(events[0].auditable_id, Some(invitation.id));
    Ok(())
}

#[laravel::test]
async fn creating_an_invitation_writes_invitation_created(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let _mail = mail::fake();

    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", "newbie@example.com"), ("role", "paralegal")])
        .await
        .assert_redirect();

    let events = events_named("invitation.created").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(admin.id));
    assert_eq!(events[0].org_id, org.id);
    assert_eq!(events[0].auditable_type.as_deref(), Some("Invitation"));
    assert_eq!(events[0].payload["email"], "newbie@example.com");
    assert_eq!(events[0].payload["role"], "paralegal");
    Ok(())
}

#[laravel::test]
async fn revoking_an_invitation_writes_invitation_revoked(
    app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (invitation, _token) = issue_invitation(&org, &admin, "newbie@example.com").await?;

    app.delete(format!("/admin/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let events = events_named("invitation.revoked").await?;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].actor_id, Some(admin.id));
    assert_eq!(events[0].auditable_id, Some(invitation.id));
    Ok(())
}

#[laravel::test]
async fn invitation_denials_are_audited(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    app.get("/admin/invitations").acting_as(&user).await.assert_not_found();
    app.post("/admin/invitations")
        .acting_as(&user)
        .form([("email", "newbie@example.com"), ("role", "paralegal")])
        .await
        .assert_not_found();

    let viewed = events_named("invitation.view.denied").await?;
    assert_eq!(viewed.len(), 1);
    assert_eq!(viewed[0].actor_id, Some(user.id));
    let created = events_named("invitation.create.denied").await?;
    assert_eq!(created.len(), 1);
    Ok(())
}

#[laravel::test]
async fn team_denials_are_audited(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    app.get("/admin/teams").acting_as(&user).await.assert_not_found();
    app.post("/admin/teams")
        .acting_as(&user)
        .form([("name", "Discovery")])
        .await
        .assert_not_found();

    let viewed = events_named("team.view.denied").await?;
    assert_eq!(viewed.len(), 1);
    assert_eq!(viewed[0].actor_id, Some(user.id));
    let managed = events_named("team.manage.denied").await?;
    assert_eq!(managed.len(), 1);
    Ok(())
}
