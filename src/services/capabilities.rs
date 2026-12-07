//! Org-level capabilities, mirroring the old app's
//! `PermissionMatrixSeeder::MATRIX`.
//!
//! The capability map is the rulebook S3 policies check. The Spatie-style
//! roles/permissions tables are deferred to S7 (S3-D03); the rules are
//! ported now, the tables later. `outside_counsel` holds no org-level
//! capability: default-deny, matter access only via explicit grants.

use crate::models::User;

/// Capability name → role names holding it, per the old app's matrix.
pub const CAPABILITIES: &[(&str, &[&str])] = &[
    (
        "org.users.manage",
        &["org_admin"],
    ),
    ("org.audit.view", &["org_admin"]),
    (
        "org.matters.create",
        &["org_admin", "attorney"],
    ),
    (
        "org.directory.view",
        &["org_admin", "attorney", "paralegal", "viewer"],
    ),
    ("org.templates.publish", &["template_editor"]),
    ("org.holds.manage", &["legal_hold"]),
];

/// True when the named role holds the named capability.
pub fn role_has_capability(role: &str, capability: &str) -> bool {
    CAPABILITIES
        .iter()
        .any(|(name, roles)| *name == capability && roles.contains(&role))
}

/// True when the user's role holds the named capability. A user with no
/// role holds nothing.
pub fn user_has_capability(user: &User, capability: &str) -> bool {
    user.role
        .as_deref()
        .is_some_and(|role| role_has_capability(role, capability))
}
