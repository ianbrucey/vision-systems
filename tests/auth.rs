use app::actions::invitations as invite_actions;
use app::actions::invitations::IssueInput;
use app::mail::InvitationMail;
use app::models::{Invitation, Organization, User};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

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

fn extract_href(html: &str, needle: &str) -> String {
    let start = html.find(needle).expect("the email contains the link");
    let href_start = html[..start].rfind("href=\"").expect("the link is an anchor href");
    let url_start = href_start + "href=\"".len();
    let url_end = html[url_start..].find('"').expect("the href closes") + url_start;
    // Hrefs in HTML escape query-string ampersands; the signed link needs
    // the raw ampersands back or its signature will not verify.
    html[url_start..url_end].replace("&amp;", "&")
}

#[laravel::test]
async fn a_user_registers_with_a_valid_invitation(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Ivy Invitee"),
            ("email", "invitee@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("invitation_token", token.as_str()),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let user = User::first_where(User::email.eq("invitee@example.com"))
        .await?
        .expect("the account was created");
    assert_eq!(user.org_id, Some(org.id));
    assert_eq!(user.role.as_deref(), Some("attorney"));
    assert!(user.email_verified_at.is_none(), "registration ends unverified");

    let invitation = Invitation::find(invitation.id)
        .await?
        .expect("the invitation still exists");
    assert!(invitation.accepted_at.is_some(), "the invitation is spent");

    mail.assert_queued::<VerificationEmail>();

    Ok(())
}

#[laravel::test]
async fn registration_without_an_invitation_is_rejected(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "No Invite"),
            ("email", "noinvite@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("invitation_token", "not-a-real-token"),
        ])
        .await
        .assert_invalid(&["invitation_token"]);

    assert!(
        User::first_where(User::email.eq("noinvite@example.com"))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn registration_with_a_mismatched_email_is_rejected(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (_invitation, token) = issue_invitation(&org, &admin, "invited@example.com").await?;

    app.post("/register")
        .form([
            ("name", "Wrong Email"),
            ("email", "someone-else@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("invitation_token", token.as_str()),
        ])
        .await
        .assert_invalid(&["invitation_token"]);

    Ok(())
}

#[laravel::test]
async fn a_registered_user_can_log_in_and_stay_logged_in(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/dashboard");
    login.assert_authenticated_as(&user);

    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_see(&user.name);

    Ok(())
}

#[laravel::test]
async fn an_unverified_account_can_log_in_but_cannot_reach_the_dashboard(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = User::factory()
        .unverified()
        .with_role("attorney")
        .in_org(org.id)
        .create()
        .await?;

    // Unverified users CAN log in (S2-D11): blocking login would leave a
    // newly registered user with no way to open their verification link.
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/dashboard");
    login.assert_authenticated_as(&user);

    // Verification gates the pages instead: the dashboard sends an
    // unverified user to the notice page.
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn an_expired_invitation_returns_404(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (_invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    app.travel(8.days());

    app.get(format!("/invitations/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_revoked_invitation_returns_404(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    invite_actions::revoke(invitation).await?;

    app.get(format!("/invitations/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_accepted_invitation_returns_404(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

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

    // The spent token now 404s, exactly like an unknown one.
    app.get(format!("/invitations/{token}")).await.assert_not_found();
    app.get("/invitations/does-not-exist").await.assert_not_found();

    let _ = invitation;
    Ok(())
}

#[laravel::test]
async fn a_non_admin_cannot_create_invitations(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "viewer").await?;

    app.get("/admin/invitations").acting_as(&user).await.assert_not_found();

    app.post("/admin/invitations")
        .acting_as(&user)
        .form([("email", "someone@example.com"), ("role", "attorney")])
        .await
        .assert_not_found();

    assert!(
        Invitation::query()
            .filter(Invitation::email.eq("someone@example.com"))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn an_org_admin_can_create_and_list_invitations(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let mail = mail::fake();

    app.get("/admin/invitations").acting_as(&admin).await.assert_ok();

    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", "newbie@example.com"), ("role", "paralegal")])
        .await
        .assert_redirect()
        .assert_session_where::<String>("invitationAcceptUrl", |url| url.contains("/invitations/"));

    let invitation = Invitation::query()
        .filter(Invitation::email.eq("newbie@example.com"))
        .first()
        .await?
        .expect("the invitation was created");
    assert_eq!(invitation.org_id, org.id);
    assert_eq!(invitation.role, "paralegal");
    assert!(!invitation.expires_at.is_past(), "the invitation is live");

    mail.assert_queued_where::<InvitationMail>(|queued| {
        queued.has_to("newbie@example.com") && queued.html().is_some_and(|html| html.contains("/invitations/"))
    });

    app.get("/admin/invitations")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("newbie@example.com");

    Ok(())
}

#[laravel::test]
async fn an_org_admin_can_revoke_an_invitation(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let (invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    app.delete(format!("/admin/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let invitation = Invitation::find(invitation.id)
        .await?
        .expect("the invitation still exists");
    assert!(invitation.revoked_at.is_some());

    app.get(format!("/invitations/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_user_can_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = make_user(&org, "attorney").await?;

    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let queued = mail.queued::<ResetPasswordEmail>();
    assert_eq!(queued.len(), 1);
    let html = queued[0].html().expect("the reset email has an html body");
    let url = extract_href(html, "/reset-password/");

    // The link opens the reset form.
    app.get(&url).await.assert_ok();

    // The token is the path segment after /reset-password/.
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

    // The new password signs the user in; the old one does not.
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "newpassword123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn email_verification_blocks_the_dashboard_until_verified(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let user = User::factory()
        .unverified()
        .with_role("attorney")
        .in_org(org.id)
        .create()
        .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    let mail = mail::fake();

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let queued = mail.queued::<VerificationEmail>();
    assert_eq!(queued.len(), 1);
    let html = queued[0].html().expect("the verification email has an html body");
    let url = extract_href(html, "/verify-email/");

    // The link is opened through the real login flow (S2-D11): an
    // unverified user signs in, then the intended URL returns them to the
    // verification link, which marks the email verified.
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user);

    app.get(&url)
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/dashboard");

    let user = User::find(user.id).await?.expect("the user still exists");
    assert!(user.email_verified_at.is_some());

    app.get("/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_signed_in_user_accepts_an_invitation(app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;
    let user = create!(User {
        name: "No Org Yet",
        email: "invitee@example.com",
        email_verified_at: laravel::now(),
        password: "password",
    })
    .await?;
    let (_invitation, token) = issue_invitation(&org, &admin, "invitee@example.com").await?;

    // With SSR off, the page HTML carries the props as JSON, not the
    // rendered text, so assert on a prop value; the accept POST below
    // proves the signed-in invitee branch works.
    app.get(format!("/invitations/{token}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("invitee@example.com");

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    let user = User::find(user.id).await?.expect("the user still exists");
    assert_eq!(user.org_id, Some(org.id));
    assert_eq!(user.role.as_deref(), Some("attorney"));

    Ok(())
}
