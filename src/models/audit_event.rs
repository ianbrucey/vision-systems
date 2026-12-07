use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Hooks, model};
use laravel::model::Changes;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{Organization, User};
use crate::services::capabilities;

/// One append-only audit row (S3-D05, 001-D04, 001-D05, 001-D11).
/// Written only by `AuditLogger` (S3-D06); the DB trigger and these model
/// hooks are the enforcement layers. There is no factory: audit rows are
/// created only through the logger, even in tests.
#[model(hooks)]
pub struct AuditEvent {
    pub id: Uuid,
    pub org_id: Uuid,
    pub actor_id: Option<u64>,
    pub event: String,
    pub auditable_type: Option<String>,
    pub auditable_id: Option<Uuid>,
    pub matter_id: Option<Uuid>,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub payload: Value,
    pub prev_hash: String,
    pub row_hash: String,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "actor_id")]
    pub actor: BelongsTo<Option<User>>,
}

impl Hooks for AuditEvent {
    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        Err(laravel::Error::msg(
            "audit_events is append-only: updates are forbidden",
        ))
    }

    async fn deleting(&self) -> laravel::Result<()> {
        Err(laravel::Error::msg(
            "audit_events is append-only: deletes are forbidden",
        ))
    }
}

pub struct AuditEventPolicy;

#[policy]
impl AuditEventPolicy {
    /// The audit log page is org-admin only (S3-D10).
    /// Denied access returns 404, never 403 (S2-D11).
    pub fn view_any(user: &User) -> Access {
        if capabilities::user_has_capability(user, "org.audit.view") {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
