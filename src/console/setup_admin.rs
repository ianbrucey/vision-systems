use laravel::console::{Console, command};
use laravel::model::create;
use rand::Rng;

use crate::models::{Organization, User};

/// Create the first organization and its first admin user.
///
/// Invite-only registration cannot create the first account, so this
/// one-time bootstrap command does. It refuses to run once an organization
/// already exists.
///
/// The initial password comes from the `VISION_SETUP_PASSWORD` environment
/// variable when it is set. When it is not set, the account is created
/// with a random password nobody knows, and the admin sets their own
/// password through the forgot-password page.
#[command("setup:admin")]
pub async fn setup_admin(
    /// The admin's email address.
    #[arg(long, default_value = "ian.b@justicequest.pro")]
    email: String,
    /// The admin's full name.
    #[arg(long, default_value = "Ian Bruce")]
    name: String,
    /// The first organization's name.
    #[arg(long, default_value = "Justice Quest")]
    org: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let system_id = Organization::system_id();

    let organizations = Organization::query().get().await?;
    if let Some(existing) = organizations.iter().find(|o| o.id != system_id) {
        console.info(format!(
            "An organization already exists ({}). Setup is a one-time bootstrap; refusing to create another.",
            existing.name
        ));
        return Ok(());
    }

    let email = email.to_lowercase();
    if let Some(user) = User::first_where(User::email.eq(&email)).await? {
        console.info(format!("An account already exists for {}. Nothing to do.", user.email));
        return Ok(());
    }

    let slug = org
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();

    let organization = create!(Organization {
        name: org,
        slug,
        settings: serde_json::json!({}),
    })
    .await?;

    let env_password = std::env::var("VISION_SETUP_PASSWORD")
        .ok()
        .filter(|password| !password.is_empty());
    let password_was_set = env_password.is_some();
    let password = match env_password {
        Some(password) => password,
        // A random password nobody knows. The admin sets their own through
        // the forgot-password page; this value is never printed or stored.
        None => {
            let bytes: [u8; 24] = rand::rng().random();
            hex::encode(bytes)
        }
    };

    let user = create!(User {
        name: name,
        email: &email,
        email_verified_at: laravel::now(),
        password: &password,
        org_id: Some(organization.id),
        role: Some("org_admin".to_string()),
    })
    .await?;

    console.success(format!(
        "Admin {} created in organization {}.",
        user.email, organization.name
    ));

    if password_was_set {
        console.info("The password came from VISION_SETUP_PASSWORD. Sign in at /login.");
    } else {
        console.info("No password was set (VISION_SETUP_PASSWORD was empty).");
        console.info(format!(
            "Open /forgot-password and request a reset link for {} to set your password.",
            user.email
        ));
    }

    Ok(())
}
