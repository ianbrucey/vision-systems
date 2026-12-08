//! Shared helpers for writing audit events from handlers.

use laravel::auth::Authenticated;
use laravel::http::Request;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{Organization, User};
use crate::services::audit_logger::{AuditLogger, LogInput};

/// Merge the request's client IP and user agent into an audit payload.
/// The logger copies these top-level keys to the row's columns.
pub fn with_request(request: &Request, mut payload: Value) -> Value {
    if let Value::Object(map) = &mut payload {
        map.insert("ip".to_string(), json!(request.ip().to_string()));
        if let Some(agent) = request.header("user-agent") {
            map.insert("user_agent".to_string(), json!(agent));
        }
    }
    payload
}

/// Resolve the caller's organization, or 404 when they have none or only
/// the System org. Admin pages never operate on the System org.
pub fn org_or_404(org_id: Option<Uuid>) -> laravel::Result<Uuid> {
    match org_id {
        Some(id) if id != Organization::system_id() => Ok(id),
        _ => Err(laravel::abort(404)),
    }
}

/// Enforce a policy decision that was already checked with `can`: when
/// denied, write the denial audit event and return 404 (S3-D07). The
/// policy stays the single source of truth; this only adds the audit.
pub async fn deny_if_forbidden(
    user: &Authenticated<User>,
    allowed: bool,
    event: &str,
    request: &Request,
) -> laravel::Result<()> {
    if !allowed {
        AuditLogger::log(
            LogInput::new(event, with_request(request, json!({}))).actor(user),
        )
        .await?;
        return Err(laravel::abort(404));
    }
    Ok(())
}
