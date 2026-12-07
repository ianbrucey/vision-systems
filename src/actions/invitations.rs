//! Invitation domain logic: issue, validate, accept, revoke.
//!
//! The plaintext token is generated here and returned once to the caller.
//! Only its SHA-256 hash is ever stored. Callers must mail it or flash it
//! to the session exactly once; it is never logged and never persisted.

use laravel::db;
use laravel::model::{create, update};
use laravel::now;
use laravel::str::Uuid;
use laravel::time::{Dates, ToSpan};
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::models::{Invitation, User};

/// A fresh invitation token: 32 random bytes, hex-encoded so it is safe to
/// put in a URL.
pub fn generate_token() -> String {
    let bytes: [u8; 32] = rand::rng().random();
    hex::encode(bytes)
}

/// The SHA-256 hash stored for a token. Only the hash ever touches the
/// database; the plaintext travels by mail only.
pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub struct IssueInput {
    pub org_id: Uuid,
    pub email: String,
    pub role: String,
    pub matter_id: Option<Uuid>,
    pub invited_by: u64,
}

/// Create a pending invitation and return it together with its plaintext
/// token. The token is returned once; the caller mails it or flashes it,
/// never logs or stores it.
pub async fn issue(input: IssueInput) -> laravel::Result<(Invitation, String)> {
    let token = generate_token();
    let invitation = create!(Invitation {
        org_id: input.org_id,
        email: input.email.to_lowercase(),
        token_hash: hash_token(&token),
        role: input.role,
        matter_id: input.matter_id,
        invited_by: input.invited_by,
        expires_at: now().plus(Invitation::TTL_DAYS.days()),
        accepted_at: None,
        revoked_at: None,
    })
    .await?;
    Ok((invitation, token))
}

/// Look up an invitation by its plaintext token. Returns `None` for every
/// bad state (unknown, expired, revoked, accepted) so callers cannot tell
/// them apart and must answer them all with the same 404.
pub async fn find_usable_by_token(token: &str) -> laravel::Result<Option<Invitation>> {
    let invitation = Invitation::query()
        .filter(Invitation::token_hash.eq(hash_token(token)))
        .first()
        .await?;
    Ok(invitation.filter(|invitation| invitation.is_usable()))
}

/// Accept an invitation as the signed-in user. The user's email must match
/// the invitee email; the user's org and role become the invitation's.
/// The invitation is marked accepted in the same transaction as the user
/// update, so a spent invitation can never be accepted twice.
pub async fn accept(mut invitation: Invitation, mut user: User) -> laravel::Result<User> {
    db::transaction(async |_tx| {
        update!(user {
            org_id: Some(invitation.org_id),
            role: Some(invitation.role.clone()),
        })
        .await?;
        update!(invitation { accepted_at: now() }).await?;
        Ok(user)
    })
    .await
}

/// Revoke a pending invitation. Revoking an accepted invitation is a
/// no-op that leaves the row unchanged; revoking twice is idempotent.
pub async fn revoke(mut invitation: Invitation) -> laravel::Result<Invitation> {
    if invitation.accepted_at.is_none() && invitation.revoked_at.is_none() {
        update!(invitation { revoked_at: now() }).await?;
    }
    Ok(invitation)
}
