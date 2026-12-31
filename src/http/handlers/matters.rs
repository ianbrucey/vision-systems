use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::audit::{deny_if_forbidden, org_or_404, with_request};
use crate::models::{Document, DocumentPage, Matter, MatterGrant, MatterPolicy, StoredFile, User};
use crate::services::audit_logger::{AuditLogger, LogInput};

#[derive(Serialize)]
struct MatterRow {
    id: laravel::str::Uuid,
    title: String,
    lifecycle_state: String,
    classification: String,
    document_count: u64,
    failed_pages: u64,
}

async fn row(matter: &Matter) -> laravel::Result<MatterRow> {
    let docs: Vec<Document> = Document::query()
        .filter(Document::matter_id.eq(matter.id))
        .get()
        .await?
        .into_iter()
        .filter(|d| d.archived_at.is_none())
        .collect();
    let doc_ids: std::collections::HashSet<laravel::str::Uuid> = docs.iter().map(|d| d.id).collect();
    let failed_pages = DocumentPage::query()
        .filter(DocumentPage::matter_id.eq(matter.id))
        .filter(DocumentPage::status.eq("failed"))
        .get()
        .await?
        .into_iter()
        .filter(|p| doc_ids.contains(&p.document_id))
        .count() as u64;
    Ok(MatterRow {
        id: matter.id,
        title: matter.title.clone(),
        lifecycle_state: matter.lifecycle_state.clone(),
        classification: matter.classification.clone(),
        document_count: docs.len() as u64,
        failed_pages,
    })
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let org_id = org_or_404(user.org_id)?;
    let all = Matter::query()
        .filter(Matter::org_id.eq(org_id))
        .order_by(Matter::updated_at.desc())
        .get()
        .await?;
    let mut matters = Vec::new();
    for matter in &all {
        if user.can(MatterPolicy::view, matter).await? {
            matters.push(row(matter).await?);
        }
    }
    let can_create = user.can(MatterPolicy::create, ()).await?;
    Ok(inertia::render("matters/Index", props! { matters, can_create }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewMatter {
    #[validate(required, max_length(255))]
    pub title: String,
    pub description: Option<String>,
}

pub async fn store(user: Authenticated<User>, input: ValidRequest<NewMatter>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::create, ()).await?,
        "matter.create.denied",
        &request,
    )
    .await?;
    let org_id = org_or_404(user.org_id)?;
    let organization = crate::models::Organization::find_or_fail(org_id).await?;
    let matter = create!(Matter {
        organization: &organization,
        creator: &*user,
        title: input.title,
        description: input.description,
    })
    .await?;
    // Creating grants the creator (brief C1).
    create!(MatterGrant {
        matter: &matter,
        user: &*user,
        granted_by: user.id,
    })
    .await
    .ok();
    AuditLogger::log(
        LogInput::new(
            "matter.created",
            with_request(&request, json!({ "matter_id": matter.id })),
        )
        .actor(&user)
        .auditable("Matter", matter.id)
        .matter(matter.id),
    )
    .await?;
    Ok(redirect!(show, &matter))
}

pub async fn show(user: Authenticated<User>, matter: Matter, request: Request) -> laravel::Result<Page> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?,
        "matter.view.denied",
        &request,
    )
    .await?;
    AuditLogger::log(
        LogInput::new(
            "matter.viewed",
            with_request(&request, json!({ "matter_id": matter.id })),
        )
        .actor(&user)
        .auditable("Matter", matter.id)
        .matter(matter.id),
    )
    .await?;

    let documents: Vec<Document> = Document::query()
        .filter(Document::matter_id.eq(matter.id))
        .order_by(Document::created_at.desc())
        .get()
        .await?
        .into_iter()
        .filter(|d| d.archived_at.is_none())
        .collect();
    let mut document_rows = Vec::new();
    let mut total_pages: u64 = 0;
    let mut failed_total: u64 = 0;
    let mut reading_total: u64 = 0;
    for document in &documents {
        let pages = DocumentPage::query()
            .filter(DocumentPage::document_id.eq(document.id))
            .get()
            .await?;
        let count = |status: &str| pages.iter().filter(|p| p.status == status).count() as u64;
        let failed = count("failed");
        let processing = count("processing") + count("pending");
        let stored = count("stored");
        total_pages += pages.len() as u64;
        failed_total += failed;
        reading_total += processing;
        document_rows.push(json!({
            "id": document.id,
            "title": document.title,
            "kind": document.kind,
            "page_start": document.page_start,
            "page_end": document.page_end,
            "pages_total": pages.len(),
            "pages_read": count("read"),
            "pages_failed": failed,
            "pages_processing": processing,
            "pages_stored": stored,
        }));
    }
    let unsearchable = failed_total + reading_total;

    let grants = MatterGrant::query()
        .filter(MatterGrant::matter_id.eq(matter.id))
        .get()
        .await?;
    let mut granted_ids = std::collections::HashSet::new();
    let mut people = Vec::new();
    for grant in &grants {
        granted_ids.insert(grant.user_id);
        if let Some(person) = User::find(grant.user_id).await? {
            people.push(json!({
                "grant_id": grant.id,
                "user_id": person.id,
                "name": person.name,
                "email": person.email,
                "role": person.role,
            }));
        }
    }
    let can_manage_people = user.can(MatterPolicy::manage_people, &matter).await?;
    let available_people = if can_manage_people {
        User::query()
            .filter(User::org_id.eq(matter.org_id))
            .order_by(User::name)
            .get()
            .await?
            .into_iter()
            .filter(|person| !granted_ids.contains(&person.id))
            .map(|person| {
                json!({
                    "user_id": person.id,
                    "name": person.name,
                    "email": person.email,
                    "role": person.role,
                })
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let files = StoredFile::query()
        .filter(StoredFile::matter_id.eq(matter.id))
        .count()
        .await?;
    let _ = files;

    Ok(inertia::render(
        "matters/Show",
        props! {
            "matter" => json!({
                "id": matter.id, "title": matter.title,
                "description": matter.description,
                "lifecycle_state": matter.lifecycle_state,
                "classification": matter.classification,
            }),
            "documents" => document_rows,
            "people" => people,
            "available_people" => available_people,
            "coverage" => json!({
                "total_pages": total_pages,
                "failed_pages": failed_total,
                "reading_pages": reading_total,
                "unsearchable_pages": unsearchable,
            }),
            "can_write" => user.can(MatterPolicy::write, &matter).await?,
            "can_manage_people" => can_manage_people,
        },
    ))
}

/// Lightweight polling endpoint for document processing status counts.
/// Enforces MatterPolicy::view (and audits denials) while returning only
/// numeric progress rollups so live polling does not spam `matter.viewed`.
pub async fn progress(
    user: Authenticated<User>,
    matter: Matter,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?,
        "matter.view.denied",
        &request,
    )
    .await?;

    let documents: Vec<Document> = Document::query()
        .filter(Document::matter_id.eq(matter.id))
        .get()
        .await?
        .into_iter()
        .filter(|d| d.archived_at.is_none())
        .collect();
    let mut rows = Vec::new();
    let mut total_pages: u64 = 0;
    let mut failed_total: u64 = 0;
    let mut reading_total: u64 = 0;
    for document in &documents {
        let pages = DocumentPage::query()
            .filter(DocumentPage::document_id.eq(document.id))
            .get()
            .await?;
        let count = |status: &str| pages.iter().filter(|p| p.status == status).count() as u64;
        let failed = count("failed");
        let processing = count("processing") + count("pending");
        let stored = count("stored");
        total_pages += pages.len() as u64;
        failed_total += failed;
        reading_total += processing;
        rows.push(json!({
            "id": document.id,
            "pages_total": pages.len(),
            "pages_read": count("read"),
            "pages_failed": failed,
            "pages_processing": processing,
            "pages_stored": stored,
        }));
    }

    Ok(Json(json!({
        "documents": rows,
        "coverage": {
            "total_pages": total_pages,
            "failed_pages": failed_total,
            "reading_pages": reading_total,
            "unsearchable_pages": failed_total + reading_total,
        },
    })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewGrant {
    #[validate(required)]
    pub user_id: u64,
}

pub async fn store_grant(
    user: Authenticated<User>,
    matter: Matter,
    input: ValidRequest<NewGrant>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::manage_people, &matter).await?,
        "matter.grant.denied",
        &request,
    )
    .await?;
    // Same-org only (C3): a grant to another org's user is a denial.
    let target = User::find(input.user_id).await?;
    let same_org = target
        .as_ref()
        .is_some_and(|person| person.org_id == Some(matter.org_id));
    if !same_org {
        deny_if_forbidden(&user, false, "matter.grant.denied", &request).await?;
    }
    let target = target.unwrap();
    let existing = MatterGrant::query()
        .filter(MatterGrant::matter_id.eq(matter.id))
        .filter(MatterGrant::user_id.eq(target.id))
        .first()
        .await?;
    if existing.is_some() {
        return Ok(
            redirect!(show, &matter).with("status", format!("{} already has access to this matter.", target.name))
        );
    }
    create!(MatterGrant {
        matter: &matter,
        user: &target,
        granted_by: user.id,
    })
    .await?;
    AuditLogger::log(
        LogInput::new(
            "matter.grant.added",
            with_request(
                &request,
                json!({ "matter_id": matter.id, "granted_user_id": target.id }),
            ),
        )
        .actor(&user)
        .auditable("Matter", matter.id)
        .matter(matter.id),
    )
    .await?;
    Ok(redirect!(show, &matter))
}

pub async fn destroy_grant(
    user: Authenticated<User>,
    matter: Matter,
    grant: MatterGrant,
    request: Request,
) -> laravel::Result<Redirect> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::manage_people, &matter).await? && grant.matter_id == matter.id,
        "matter.grant.denied",
        &request,
    )
    .await?;
    let granted_user_id = grant.user_id;
    grant.delete().await?;
    AuditLogger::log(
        LogInput::new(
            "matter.grant.removed",
            with_request(
                &request,
                json!({ "matter_id": matter.id, "granted_user_id": granted_user_id }),
            ),
        )
        .actor(&user)
        .auditable("Matter", matter.id)
        .matter(matter.id),
    )
    .await?;
    Ok(redirect!(show, &matter))
}
