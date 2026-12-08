use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::handlers::audit;
use crate::models::{AuditEvent, AuditEventPolicy, Organization, User};
use crate::services::audit_logger::{AuditLogger, LogInput};

#[laravel::query]
pub struct AuditFilters {
    #[default]
    event: String,
    #[default]
    actor: String,
}

#[derive(Serialize)]
struct AuditEventRow {
    id: Uuid,
    event: String,
    actor_id: Option<u64>,
    actor_email: Option<String>,
    auditable_type: Option<String>,
    auditable_id: Option<Uuid>,
    ip: Option<String>,
    payload: Value,
    created_at: Timestamp,
}

pub async fn index(
    user: Authenticated<User>,
    Query(filters): Query<AuditFilters>,
    request: Request,
) -> laravel::Result<Page> {
    // Denials on this page are audited (S3-D07): check `can` first, log
    // the denial, then answer 404.
    if !user.can(AuditEventPolicy::view_any, ()).await? {
        AuditLogger::log(
            LogInput::new(
                "audit.view.denied",
                audit::with_request(&request, json!({})),
            )
            .actor(&user),
        )
        .await?;
        return Err(laravel::abort(404));
    }

    let org_id = audit::org_or_404(user.org_id)?;
    let organization = Organization::find(org_id).await?;

    let mut query = AuditEvent::query().filter(AuditEvent::org_id.eq(org_id));
    if !filters.event.is_empty() {
        query = query.filter(AuditEvent::event.eq(filters.event.clone()));
    }
    if !filters.actor.is_empty() {
        let actors = User::query()
            .filter(User::org_id.eq(org_id))
            .filter(User::email.contains(&filters.actor))
            .get()
            .await?;
        let ids: Vec<u64> = actors.into_iter().map(|actor| actor.id).collect();
        query = query.filter(AuditEvent::actor_id.is_in(ids));
    }

    let paginator = query
        .order_by(AuditEvent::created_at.desc())
        .order_by(AuditEvent::id.desc())
        .paginate(25)
        .await?
        .with_query_string();
    let current_page = paginator.current_page();
    let last_page = paginator.last_page();
    let total = paginator.total();
    let prev_page_url = paginator.previous_page_url();
    let next_page_url = paginator.next_page_url();
    let events = paginator.into_items();

    let actor_ids: Vec<u64> = events.iter().filter_map(|event| event.actor_id).collect();
    let actors = if actor_ids.is_empty() {
        Vec::new()
    } else {
        User::query()
            .filter(User::id.is_in(&actor_ids))
            .get()
            .await?
    };
    let actor_emails: HashMap<u64, String> = actors
        .into_iter()
        .map(|actor| (actor.id, actor.email))
        .collect();

    let rows = events
        .into_iter()
        .map(|event| AuditEventRow {
            id: event.id,
            event: event.event,
            actor_id: event.actor_id,
            actor_email: event
                .actor_id
                .and_then(|id| actor_emails.get(&id).cloned()),
            auditable_type: event.auditable_type,
            auditable_id: event.auditable_id,
            ip: event.ip,
            payload: event.payload,
            created_at: event.created_at,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "admin/AuditEvents",
        props! {
            "events" => rows,
            "filters" => props! {
                "event" => filters.event,
                "actor" => filters.actor,
            },
            "pagination" => props! {
                "current_page" => current_page,
                "last_page" => last_page,
                "total" => total,
                "prev_page_url" => prev_page_url,
                "next_page_url" => next_page_url,
            },
            "orgName" => organization.map(|organization| organization.name),
        },
    ))
}
