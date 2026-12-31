use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::ValidRequest;
use serde_json::json;
use sha2::Digest;

use crate::http::handlers::audit::{deny_if_forbidden, with_request};
use crate::jobs::{ProcessDocumentChunk, ProcessDocumentPage, ProcessMediaDocument};
use crate::models::{Document, DocumentPage, Matter, MatterPolicy, OcrRun, StoredFile, TextUnit, User};
use crate::services::audit_logger::{AuditLogger, LogInput};
use crate::services::intake::{self, FileKind};
use crate::services::mistral::{AudioProvider, VisionProvider};
use crate::services::ocr::{CHUNK_PAGES, Provider as OcrProvider};
use crate::services::search as fts;

#[laravel::input]
#[validate(authenticated)]
pub struct UploadDocument {
    pub file: UploadedFile,
}

fn audit_event<'a>(
    event: &'a str,
    user: &'a User,
    request: &Request,
    matter: &Matter,
    payload: serde_json::Value,
) -> LogInput<'a> {
    LogInput::new(event, with_request(request, payload))
        .actor(user)
        .auditable("Matter", matter.id)
        .matter(matter.id)
}

pub async fn store(
    user: Authenticated<User>,
    matter: Matter,
    input: ValidRequest<UploadDocument>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::write, &matter).await?,
        "document.upload.denied",
        &request,
    )
    .await?;

    let name = {
        let claimed = input.file.client_name();
        if claimed.trim().is_empty() {
            "document".to_string()
        } else {
            claimed.to_string()
        }
    };
    let bytes = input.file.bytes().await?;
    let kind = FileKind::from_filename(&name);

    // PDFs must be real, readable, unencrypted, and <= 500 pages (C4).
    // Non-PDF files are accepted across all Vision filetypes and dispatched
    // to the right extractor or stored unchanged.
    let page_count = if kind == FileKind::Pdf {
        let parsed = if bytes.starts_with(b"%PDF") {
            lopdf::Document::load_mem(&bytes).ok()
        } else {
            None
        };
        let Some(parsed) = parsed else {
            return Ok(Redirect::back().with(
                "status",
                format!("“{name}” is not a readable PDF, so it was not added."),
            ));
        };
        if parsed.is_encrypted() {
            return Ok(Redirect::back().with("status", format!("“{name}” is encrypted, so it was not added.")));
        }
        let pages = parsed.get_pages().len() as i32;
        if pages == 0 {
            return Ok(Redirect::back().with("status", format!("“{name}” has no pages, so it was not added.")));
        }
        if pages > 500 {
            return Ok(Redirect::back().with(
                "status",
                format!("“{name}” has {pages} pages; the limit is 500, so it was not added."),
            ));
        }
        pages
    } else {
        1
    };

    let sha256 = sha2::Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let existing = StoredFile::query()
        .filter(StoredFile::matter_id.eq(matter.id))
        .filter(StoredFile::sha256.eq(sha256.clone()))
        .first()
        .await?;
    if let Some(existing) = existing {
        let existing_document = Document::query()
            .filter(Document::file_id.eq(existing.id))
            .first()
            .await?;
        if let Some(mut doc) = existing_document {
            if doc.archived_at.is_some() {
                update!(doc {
                    archived_at: None::<laravel::time::Timestamp>,
                    archived_by: None::<u64>,
                    archive_reason: None::<String>,
                })
                .await?;
                // If this restored PDF still has failed pages, reset and re-queue them
                // so re-uploading actually tries processing again.
                let mut requeued = false;
                if doc.kind.as_deref() == Some("pdf") || doc.kind.is_none() {
                    let pages = DocumentPage::query()
                        .filter(DocumentPage::document_id.eq(doc.id))
                        .get()
                        .await?;
                    let mut has_failed = false;
                    for mut p in pages {
                        if p.status == "failed" {
                            update!(p {
                                status: "pending".to_string(),
                                failure_reason: None::<String>,
                            })
                            .await?;
                            has_failed = true;
                        }
                    }
                    if has_failed {
                        let mut jobs = Vec::new();
                        let mut chunk_start = doc.page_start;
                        while chunk_start <= doc.page_end {
                            let chunk_end = (chunk_start + CHUNK_PAGES - 1).min(doc.page_end);
                            jobs.push(ProcessDocumentChunk {
                                document_id: doc.id,
                                page_start: chunk_start,
                                page_end: chunk_end,
                                force: false,
                            });
                            chunk_start = chunk_end + 1;
                        }
                        laravel::queue::batch(jobs).await?;
                        requeued = true;
                    }
                }
                AuditLogger::log(audit_event(
                    "document.restored",
                    &user,
                    &request,
                    &matter,
                    json!({ "document_id": doc.id, "requeued": requeued }),
                ))
                .await?;
                let msg = if requeued {
                    format!("“{}” was restored and queued to read again.", doc.title)
                } else {
                    format!("“{}” was restored from removed documents.", doc.title)
                };
                return Ok(redirect!(crate::http::handlers::matters::show, &matter).with("status", msg));
            }
            return Ok(Redirect::back().with(
                "status",
                format!(
                    "This file is already in the matter as “{}”, so it was not added again.",
                    doc.title
                ),
            ));
        }
        return Ok(Redirect::back().with(
            "status",
            format!("This file is already in the matter as “{name}”, so it was not added again."),
        ));
    }

    let file_id = laravel::str::uuid();
    let ext = intake::extension_of(&name);
    let stored_path = if ext.is_empty() {
        format!("matters/{}/{file_id}", matter.id)
    } else {
        format!("matters/{}/{file_id}.{ext}", matter.id)
    };
    storage::put(&stored_path, bytes.as_slice()).await?;
    let organization = crate::models::Organization::find_or_fail(matter.org_id).await?;
    let stored = create!(StoredFile {
        organization: &organization,
        matter: &matter,
        uploader: &*user,
        original_name: name.clone(),
        stored_path: stored_path,
        sha256: sha256,
        byte_size: bytes.len() as i64,
        page_count: Some(page_count),
    })
    .await?;
    let stored = StoredFile::find_or_fail(stored.id).await?;
    let title = intake::title_from_filename(&name);
    let document = create!(Document {
        organization: &organization,
        matter: &matter,
        file: &stored,
        title: title,
        kind: Some(kind.db_label().to_string()),
        page_start: 1,
        page_end: page_count,
    })
    .await?;

    if kind == FileKind::Pdf {
        for page_number in 1..=page_count {
            create!(DocumentPage {
                org_id: matter.org_id,
                matter_id: matter.id,
                file_id: stored.id,
                document_id: document.id,
                page_number: page_number,
            })
            .await?;
        }
        let mut jobs = Vec::new();
        let mut chunk_start = 1;
        while chunk_start <= page_count {
            let chunk_end = (chunk_start + CHUNK_PAGES - 1).min(page_count);
            jobs.push(ProcessDocumentChunk {
                document_id: document.id,
                page_start: chunk_start,
                page_end: chunk_end,
                force: false,
            });
            chunk_start = chunk_end + 1;
        }
        laravel::queue::batch(jobs).await?;
    } else if (kind == FileKind::Audio && !matches!(AudioProvider::from_env(), AudioProvider::Disabled))
        || (kind == FileKind::Image
            && (matches!(OcrProvider::from_env(), OcrProvider::Datalab { .. })
                || !matches!(VisionProvider::from_env(), VisionProvider::Disabled)))
    {
        let page = create!(DocumentPage {
            org_id: matter.org_id,
            matter_id: matter.id,
            file_id: stored.id,
            document_id: document.id,
            page_number: 1,
        })
        .await?;
        ProcessMediaDocument {
            document_id: document.id,
            page_id: page.id,
        }
        .dispatch()
        .await?;
    } else {
        let mut page = create!(DocumentPage {
            org_id: matter.org_id,
            matter_id: matter.id,
            file_id: stored.id,
            document_id: document.id,
            page_number: 1,
        })
        .await?;
        let (provider, blocks) = intake::extract_local(kind, &bytes);
        intake::persist_non_pdf(&document, &mut page, provider, blocks, &name).await?;
    }

    AuditLogger::log(audit_event(
        "document.uploaded",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id, "pages": page_count }),
    ))
    .await?;
    Ok(redirect!(crate::http::handlers::matters::show, &matter))
}

#[laravel::query]
pub struct DocumentViewQuery {
    pub page: Option<i32>,
    pub unit: Option<laravel::str::Uuid>,
    pub run: Option<laravel::str::Uuid>,
}

pub async fn show(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    Query(query): Query<DocumentViewQuery>,
    request: Request,
) -> laravel::Result<Page> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?
            && document.matter_id == matter.id
            && document.archived_at.is_none(),
        "document.view.denied",
        &request,
    )
    .await?;
    AuditLogger::log(audit_event(
        "document.viewed",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id }),
    ))
    .await?;

    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .order_by(DocumentPage::page_number)
        .get()
        .await?;
    let mut page_rows = Vec::new();
    for page in &pages {
        let runs = OcrRun::query()
            .filter(OcrRun::document_page_id.eq(page.id))
            .order_by(OcrRun::created_at.desc())
            .get()
            .await?;
        let selected_run = match query.run {
            Some(run_id) if runs.iter().any(|run| run.id == run_id) => Some(run_id),
            _ => runs.first().map(|run| run.id),
        };
        let units = match selected_run {
            Some(run_id) => {
                TextUnit::query()
                    .filter(TextUnit::document_page_id.eq(page.id))
                    .filter(TextUnit::ocr_run_id.eq(run_id))
                    .order_by(TextUnit::sequence)
                    .get()
                    .await?
            }
            None => Vec::new(),
        };
        let units: Vec<_> = units
            .into_iter()
            .map(|unit| {
                json!({
                    "id": unit.id, "sequence": unit.sequence, "kind": unit.kind,
                    "text": unit.text, "html_content": unit.html_content,
                    "external_ref": unit.external_ref, "section_id": unit.section_id,
                    "corrected_text": unit.corrected_text,
                    "bbox": unit.bbox, "confidence": unit.confidence,
                    "needs_check": unit.needs_check,
                    "cross_page_group": unit.cross_page_group,
                    "ocr_run_id": unit.ocr_run_id,
                })
            })
            .collect();
        page_rows.push(json!({
            "id": page.id, "page_number": page.page_number,
            "status": page.status, "failure_reason": page.failure_reason,
            "units": units,
            "page_url": format!(
                "/matters/{}/documents/{}/pages/{}/file",
                matter.id, document.id, page.id
            ),
            "thumb_url": format!(
                "/matters/{}/documents/{}/pages/{}/thumb",
                matter.id, document.id, page.id
            ),
        }));
    }
    let sections = fts::get_section_tree(matter.org_id, matter.id, document.id).await?;

    Ok(inertia::render(
        "matters/Document",
        props! {
            "matter" => json!({ "id": matter.id, "title": matter.title, "classification": matter.classification }),
            "document" => json!({
                "id": document.id,
                "title": document.title,
                "kind": document.kind.unwrap_or_else(|| "pdf".to_string()),
                "page_start": document.page_start,
                "page_end": document.page_end,
            }),
            "sections" => sections,
            "pages" => page_rows,
            "initial_page" => query.page,
            "initial_unit" => query.unit,
            "can_write" => user.can(MatterPolicy::write, &matter).await?,
        },
    ))
}

/// The page's own PDF, split on demand and served only here (004-D02):
/// no public URL exists for any original.
pub async fn page_file(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    page: DocumentPage,
    request: Request,
) -> laravel::Result<laravel::storage::FileResponse> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?
            && document.matter_id == matter.id
            && page.document_id == document.id,
        "document.download.denied",
        &request,
    )
    .await?;
    let file = StoredFile::find_or_fail(document.file_id).await?;
    let serve_path = if document.kind.as_deref() == Some("pdf") || document.kind.is_none() {
        match split_page_path(&file, page.page_number).await {
            Some(path) => path,
            None => file.stored_path.clone(),
        }
    } else {
        file.stored_path.clone()
    };
    AuditLogger::log(audit_event(
        "document.downloaded",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id, "page": page.page_number }),
    ))
    .await?;
    storage::response(&serve_path)
}

/// Authorized PNG thumbnail for a single PDF page (cached in private storage).
/// Uses `pdftoppm` when available (Linux/Poppler) and falls back to macOS
/// `qlmanage -t`. Returns 404 cleanly if neither tool can render a PNG.
pub async fn page_thumb(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    page: DocumentPage,
    request: Request,
) -> laravel::Result<laravel::storage::FileResponse> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?
            && document.matter_id == matter.id
            && document.archived_at.is_none()
            && page.document_id == document.id,
        "document.download.denied",
        &request,
    )
    .await?;
    if document.kind.as_deref() != Some("pdf") && document.kind.is_some() {
        return Err(laravel::abort(404));
    }
    let file = StoredFile::find_or_fail(document.file_id).await?;
    let thumb_path = format!("matters/{}/thumbs/{}/{}.png", file.matter_id, file.id, page.page_number);
    if !storage::exists(&thumb_path).await.unwrap_or(false) {
        let Some(page_pdf_path) = split_page_path(&file, page.page_number).await else {
            return Err(laravel::abort(404));
        };
        let pdf_bytes = storage::get_with_limit(&page_pdf_path, 32 * 1024 * 1024).await?;
        let Some(png_bytes) = render_pdf_thumbnail(&pdf_bytes) else {
            return Err(laravel::abort(404));
        };
        storage::put(&thumb_path, png_bytes).await?;
    }
    storage::response(&thumb_path)
}

fn render_pdf_thumbnail(pdf_bytes: &[u8]) -> Option<Vec<u8>> {
    let dir = std::env::temp_dir().join(format!("vs-thumb-{}", laravel::str::uuid()));
    std::fs::create_dir_all(&dir).ok()?;
    let input = dir.join("page.pdf");
    std::fs::write(&input, pdf_bytes).ok()?;

    // 1. Poppler pdftoppm (standard on Linux servers).
    let prefix = dir.join("out");
    let poppler = std::process::Command::new("pdftoppm")
        .arg("-png")
        .arg("-f")
        .arg("1")
        .arg("-l")
        .arg("1")
        .arg("-scale-to")
        .arg("240")
        .arg("-singlefile")
        .arg(&input)
        .arg(&prefix)
        .status();
    if poppler.is_ok_and(|s| s.success())
        && let Ok(bytes) = std::fs::read(dir.join("out.png"))
    {
        let _ = std::fs::remove_dir_all(&dir);
        return Some(bytes);
    }

    // 2. macOS QuickLook fallback (built in on macOS).
    let ql = std::process::Command::new("qlmanage")
        .arg("-t")
        .arg("-s")
        .arg("240")
        .arg("-o")
        .arg(&dir)
        .arg(&input)
        .output();
    if ql.is_ok_and(|o| o.status.success())
        && let Ok(bytes) = std::fs::read(dir.join("page.pdf.png"))
    {
        let _ = std::fs::remove_dir_all(&dir);
        return Some(bytes);
    }

    let _ = std::fs::remove_dir_all(&dir);
    None
}

/// Lightweight polling endpoint for `Document.tsx` when opened mid-processing.
/// Enforces `MatterPolicy::view` (404 + audit denial) and returns counts only.
pub async fn progress(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?
            && document.matter_id == matter.id
            && document.archived_at.is_none(),
        "document.view.denied",
        &request,
    )
    .await?;
    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .get()
        .await?;
    let count = |status: &str| pages.iter().filter(|p| p.status == status).count() as u64;
    Ok(Json(json!({
        "pages_total": pages.len(),
        "pages_read": count("read"),
        "pages_failed": count("failed"),
        "pages_processing": count("processing") + count("pending"),
    })))
}

/// Split one page out with qpdf when it is available and store it on
/// the disk; the caller falls back to the whole file, which a PDF
/// viewer still opens at the requested page.
async fn split_page_path(file: &StoredFile, page_number: i32) -> Option<String> {
    let page_path = format!("matters/{}/pages/{}/{page_number}.pdf", file.matter_id, file.id);
    let bytes = storage::get_with_limit(&file.stored_path, 128 * 1024 * 1024)
        .await
        .ok()?;
    let page_bytes = split_page(&bytes, page_number)?;
    storage::put(&page_path, page_bytes).await.ok()?;
    Some(page_path)
}

fn split_page(pdf: &[u8], page_number: i32) -> Option<Vec<u8>> {
    let dir = std::env::temp_dir().join(format!(
        "vs-page-{}-{}-{page_number}",
        std::process::id(),
        laravel::str::uuid()
    ));
    std::fs::create_dir_all(&dir).ok()?;
    let input = dir.join("in.pdf");
    let output = dir.join("out.pdf");
    std::fs::write(&input, pdf).ok()?;
    let status = std::process::Command::new("qpdf")
        .arg(&input)
        .arg("--pages")
        .arg(".")
        .arg(format!("{page_number}"))
        .arg("--")
        .arg(&output)
        .status()
        .ok()?;
    let bytes = if status.success() {
        std::fs::read(&output).ok()
    } else {
        None
    };
    let _ = std::fs::remove_dir_all(&dir);
    bytes
}

pub async fn retry_page(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    page: DocumentPage,
    request: Request,
) -> laravel::Result<Redirect> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::write, &matter).await?
            && document.matter_id == matter.id
            && page.document_id == document.id,
        "document.page.retry.denied",
        &request,
    )
    .await?;
    let mut page = page;
    update!(page {
        status: "pending".to_string(),
        failure_reason: None::<String>
    })
    .await?;
    ProcessDocumentPage {
        page_id: page.id,
        force: true,
    }
    .dispatch()
    .await?;
    AuditLogger::log(audit_event(
        "document.page.retried",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id, "page": page.page_number }),
    ))
    .await?;
    Ok(redirect!(show, &matter, &document))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Correction {
    #[validate(required, max_length(100_000))]
    pub corrected_text: String,
}

pub async fn correct_unit(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    unit: TextUnit,
    input: ValidRequest<Correction>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::write, &matter).await?
            && document.matter_id == matter.id
            && unit.document_id == document.id,
        "document.text.correct.denied",
        &request,
    )
    .await?;
    let mut unit = unit;
    update!(unit {
        corrected_text: Some(input.corrected_text)
    })
    .await?;
    AuditLogger::log(audit_event(
        "document.text.corrected",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id, "unit_id": unit.id }),
    ))
    .await?;
    Ok(redirect!(show, &matter, &document))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ArchiveDocument {
    pub reason: Option<String>,
}

/// Soft-delete / remove a document from active matter views and search
/// while preserving files, OCR runs, and audit history.
pub async fn archive(
    user: Authenticated<User>,
    matter: Matter,
    document: Document,
    input: ValidRequest<ArchiveDocument>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::write, &matter).await? && document.matter_id == matter.id,
        "document.archive.denied",
        &request,
    )
    .await?;
    let mut document = document;
    let now = Some(laravel::now());
    let reason = input.reason.map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    update!(document {
        archived_at: now,
        archived_by: Some(user.id),
        archive_reason: reason,
    })
    .await?;
    AuditLogger::log(audit_event(
        "document.archived",
        &user,
        &request,
        &matter,
        json!({ "document_id": document.id }),
    ))
    .await?;
    Ok(redirect!(crate::http::handlers::matters::show, &matter)
        .with("status", "Document removed from the active matter list."))
}

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub async fn search(
    user: Authenticated<User>,
    matter: Matter,
    Query(query): Query<SearchQuery>,
    request: Request,
) -> laravel::Result<Page> {
    deny_if_forbidden(
        &user,
        user.can(MatterPolicy::view, &matter).await?,
        "document.search.denied",
        &request,
    )
    .await?;
    AuditLogger::log(audit_event(
        "document.searched",
        &user,
        &request,
        &matter,
        json!({ "matter_id": matter.id }),
    ))
    .await?;
    let term = query.q.unwrap_or_default().trim().to_string();
    let results = if term.is_empty() {
        Vec::new()
    } else {
        fts::search_keyword(matter.org_id, matter.id, &term, 50).await?
    };

    let active_docs: std::collections::HashSet<laravel::str::Uuid> = Document::query()
        .filter(Document::matter_id.eq(matter.id))
        .get()
        .await?
        .into_iter()
        .filter(|d| d.archived_at.is_none())
        .map(|d| d.id)
        .collect();
    let pages: Vec<DocumentPage> = DocumentPage::query()
        .filter(DocumentPage::matter_id.eq(matter.id))
        .get()
        .await?
        .into_iter()
        .filter(|p| active_docs.contains(&p.document_id))
        .collect();
    let failed_pages = pages.iter().filter(|p| p.status == "failed").count() as u64;
    let reading_pages = pages
        .iter()
        .filter(|p| matches!(p.status.as_str(), "pending" | "processing"))
        .count() as u64;
    let unsearchable = failed_pages + reading_pages;

    Ok(inertia::render(
        "matters/Search",
        props! {
            "matter" => json!({ "id": matter.id, "title": matter.title }),
            "q" => term.to_lowercase(),
            "results" => results,
            "failed_pages" => failed_pages,
            "reading_pages" => reading_pages,
            "unsearchable_pages" => unsearchable,
        },
    ))
}
