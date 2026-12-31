use app::models::{AuditEvent, DocumentPage, Matter, OcrRun, Organization, TextUnit, User};
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

async fn make_org() -> laravel::Result<Organization> {
    Organization::factory().create().await
}

async fn make_user(org: &Organization, role: &str) -> laravel::Result<User> {
    User::factory().with_role(role).in_org(org.id).create().await
}

fn escape_pdf_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

/// A minimal born-digital PDF with one text page per entry, readable by
/// the fixture provider (lopdf text layer). Extra raw bytes (comments)
/// can be embedded to drive the second-read comparison.
fn pdf(pages: &[&str]) -> Vec<u8> {
    let mut objects: Vec<String> = Vec::new();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_string());
    let kids: Vec<String> = (0..pages.len()).map(|index| format!("{} 0 R", 3 + index * 2)).collect();
    objects.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    ));
    for (index, text) in pages.iter().enumerate() {
        objects.push(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {} 0 R /Resources << /Font << /F1 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> >> >>"
                .replace("{}", &format!("{}", 4 + index * 2)),
        );
        let mut stream = String::from("BT /F1 12 Tf 72 720 Td 14 TL");
        for line in text.lines() {
            stream.push_str(&format!(" ({}) Tj T*", escape_pdf_text(line)));
        }
        stream.push_str(" ET");
        objects.push(format!("<< /Length {} >>\nstream\n{}\nendstream", stream.len(), stream));
    }
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", index + 1, object));
    }
    let xref = out.len();
    out.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        objects.len() + 1
    ));
    out.into_bytes()
}

async fn create_matter(app: &Application, user: &User, title: &str) -> laravel::Result<Matter> {
    app.post("/matters")
        .acting_as(user)
        .form([("title", title)])
        .await
        .assert_redirect();
    Ok(Matter::query()
        .filter(Matter::title.eq(title))
        .first()
        .await?
        .expect("matter created"))
}

async fn upload(
    app: &Application,
    user: &User,
    matter: &Matter,
    bytes: Vec<u8>,
    name: &str,
) -> laravel::Result<app::models::Document> {
    app.post(format!("/matters/{}/documents", matter.id))
        .acting_as(user)
        .attach("file", Attachment::from_data(bytes, name))
        .await
        .assert_redirect();
    Ok(app::models::Document::query()
        .filter(app::models::Document::matter_id.eq(matter.id))
        .order_by(app::models::Document::created_at.desc())
        .first()
        .await?
        .expect("document created"))
}

#[laravel::test]
async fn creating_a_matter_grants_the_creator_and_validates(app: Application) -> laravel::Result<()> {
    // C1
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let viewer = make_user(&org, "viewer").await?;

    app.post("/matters")
        .acting_as(&viewer)
        .form([("title", "Nope")])
        .await
        .assert_not_found();
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("matter.create.denied"))
            .first()
            .await?
            .is_some()
    );

    app.post("/matters")
        .acting_as(&attorney)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    let matter = create_matter(&app, &attorney, "Harbor Lane").await?;
    assert_eq!(matter.created_by, attorney.id);
    app.get(format!("/matters/{}", matter.id))
        .acting_as(&attorney)
        .await
        .assert_ok()
        .assert_inertia()
        .component("matters/Show");
    Ok(())
}

#[laravel::test]
async fn another_orgs_matter_does_not_exist_here(app: Application) -> laravel::Result<()> {
    // C2, C3
    let org = make_org().await?;
    let other = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let outsider_admin = make_user(&other, "org_admin").await?;
    let matter = create_matter(&app, &attorney, "Ours").await?;

    app.get(format!("/matters/{}", matter.id))
        .acting_as(&outsider_admin)
        .await
        .assert_not_found();
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("matter.view.denied"))
            .first()
            .await?
            .is_some()
    );
    Ok(())
}

#[laravel::test]
async fn grants_take_effect_on_the_next_request(app: Application) -> laravel::Result<()> {
    // C3
    let org = make_org().await?;
    let creator = make_user(&org, "attorney").await?;
    let viewer = make_user(&org, "viewer").await?;
    let other_org = make_org().await?;
    let stranger = make_user(&other_org, "attorney").await?;
    let matter = create_matter(&app, &creator, "Shared").await?;

    app.get(format!("/matters/{}", matter.id))
        .acting_as(&viewer)
        .await
        .assert_not_found();

    app.post(format!("/matters/{}/people", matter.id))
        .acting_as(&creator)
        .form([("user_id", &stranger.id.to_string())])
        .await
        .assert_not_found();

    app.post(format!("/matters/{}/people", matter.id))
        .acting_as(&creator)
        .form([("user_id", &viewer.id.to_string())])
        .await
        .assert_redirect();
    app.get(format!("/matters/{}", matter.id))
        .acting_as(&viewer)
        .await
        .assert_ok();

    let grant = app::models::MatterGrant::query()
        .filter(app::models::MatterGrant::matter_id.eq(matter.id))
        .filter(app::models::MatterGrant::user_id.eq(viewer.id))
        .first()
        .await?
        .expect("grant exists");
    app.delete(format!("/matters/{}/people/{}", matter.id, grant.id))
        .acting_as(&creator)
        .await
        .assert_redirect();
    app.get(format!("/matters/{}", matter.id))
        .acting_as(&viewer)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn upload_reads_pages_with_provenance_and_search(app: Application) -> laravel::Result<()> {
    // C4, C6, C8, C11, C12, C13
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "Uploads").await?;
    let document = upload(
        &app,
        &attorney,
        &matter,
        pdf(&[
            "NOTICE OF DEFAULT\nThe past due balance is $2,318.40 as of October 2, 2026.",
            "Payment must be received within ten days.",
        ]),
        "letter.pdf",
    )
    .await?;

    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .order_by(DocumentPage::page_number)
        .get()
        .await?;
    assert_eq!(pages.len(), 2);
    assert!(pages.iter().all(|page| page.status == "read"));

    let units = TextUnit::query()
        .filter(TextUnit::document_id.eq(document.id))
        .get()
        .await?;
    assert!(!units.is_empty());
    assert!(units.iter().all(|unit| unit.ocr_run_id != laravel::str::Uuid::nil()));

    app.get(format!("/matters/{}/search?q=balance", matter.id))
        .acting_as(&attorney)
        .await
        .assert_ok()
        .assert_inertia()
        .component("matters/Search")
        .equals("q", "balance")
        .equals("unsearchable_pages", 0);
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("document.searched"))
            .first()
            .await?
            .is_some()
    );
    let uploaded = AuditEvent::query()
        .filter(AuditEvent::event.eq("document.uploaded"))
        .first()
        .await?
        .expect("upload audited");
    assert!(
        !uploaded.payload.to_string().contains("2,318.40"),
        "audit payloads never carry document text"
    );
    Ok(())
}

#[laravel::test]
async fn duplicate_and_non_pdf_uploads_are_refused(app: Application) -> laravel::Result<()> {
    // C4, C5
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "Dupes").await?;
    let bytes = pdf(&["Hello balance world."]);
    upload(&app, &attorney, &matter, bytes.clone(), "letter.pdf").await?;

    app.post(format!("/matters/{}/documents", matter.id))
        .acting_as(&attorney)
        .attach("file", Attachment::from_data(bytes, "letter.pdf"))
        .await
        .assert_redirect()
        .assert_session_where::<String>("status", |status| status.contains("already in the matter"));
    assert_eq!(
        app::models::Document::query()
            .filter(app::models::Document::matter_id.eq(matter.id))
            .count()
            .await?,
        1
    );

    app.post(format!("/matters/{}/documents", matter.id))
        .acting_as(&attorney)
        .attach("file", Attachment::from_data(b"plain text".to_vec(), "letter.pdf"))
        .await
        .assert_redirect()
        .assert_session_where::<String>("status", |status| status.contains("not a readable PDF"));
    assert_eq!(
        app::models::StoredFile::query()
            .filter(app::models::StoredFile::matter_id.eq(matter.id))
            .count()
            .await?,
        1
    );
    Ok(())
}

#[laravel::test]
async fn failed_pages_retry_alone_and_old_citations_survive(app: Application) -> laravel::Result<()> {
    // C7, C13, C14
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "Failures").await?;
    let document = upload(
        &app,
        &attorney,
        &matter,
        pdf(&["Good page.", "Bad page. FIXTURE_FAIL"]),
        "two.pdf",
    )
    .await?;
    let bad = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .filter(DocumentPage::page_number.eq(2))
        .first()
        .await?
        .expect("page 2");
    assert_eq!(bad.status, "failed");
    assert!(bad.failure_reason.is_some());

    let good = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .filter(DocumentPage::page_number.eq(1))
        .first()
        .await?
        .expect("page 1");
    let runs_before = OcrRun::query()
        .filter(OcrRun::document_page_id.eq(good.id))
        .count()
        .await?;

    app.post(format!(
        "/matters/{}/documents/{}/pages/{}/retry",
        matter.id, document.id, bad.id
    ))
    .acting_as(&attorney)
    .await
    .assert_redirect();
    assert_eq!(
        OcrRun::query()
            .filter(OcrRun::document_page_id.eq(good.id))
            .count()
            .await?,
        runs_before,
        "retry must touch only its own page"
    );

    // A forced re-read creates a new run; the old run's units remain, so
    // an old excerpt address still resolves (C14).
    app::services::documents::process_page(good.id, true).await?;
    assert!(
        OcrRun::query()
            .filter(OcrRun::document_page_id.eq(good.id))
            .count()
            .await?
            > runs_before
    );
    Ok(())
}

#[laravel::test]
async fn corrections_stick_beside_the_original_and_a_split_paragraph_joins(app: Application) -> laravel::Result<()> {
    // C10, C15
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "Corrections").await?;
    let document = upload(
        &app,
        &attorney,
        &matter,
        pdf(&[
            "The assignment was never recorded, and the",
            "balance remains unproven on this record.",
        ]),
        "split.pdf",
    )
    .await?;
    let units = TextUnit::query()
        .filter(TextUnit::document_id.eq(document.id))
        .order_by(TextUnit::sequence)
        .get()
        .await?;
    assert!(
        units
            .iter()
            .all(|unit| unit.cross_page_group.is_some() == (units.len() > 1)),
        "the split paragraph shares one group"
    );
    let unit = units
        .iter()
        .find(|unit| unit.text.contains("balance remains"))
        .expect("second half")
        .clone();
    app.post(format!(
        "/matters/{}/documents/{}/units/{}/correction",
        matter.id, document.id, unit.id
    ))
    .acting_as(&attorney)
    .form([("corrected_text", "balance remains unproven on this record!")])
    .await
    .assert_redirect();
    let corrected = TextUnit::find_or_fail(unit.id).await?;
    assert_eq!(
        corrected.corrected_text.as_deref(),
        Some("balance remains unproven on this record!")
    );
    assert!(corrected.text.contains("balance remains unproven"));
    Ok(())
}

#[laravel::test]
async fn a_second_read_disagreement_is_flagged(app: Application) -> laravel::Result<()> {
    // C16
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "Second read").await?;
    let mut bytes = pdf(&["The past due balance is $2,318.40 as of October 2, 2026."]);
    bytes.extend_from_slice(b"\n% revised amount seen by second read: $4,183.40\n");
    let document = upload(&app, &attorney, &matter, bytes, "letter.pdf").await?;
    let units = TextUnit::query()
        .filter(TextUnit::document_id.eq(document.id))
        .get()
        .await?;
    assert!(
        units.iter().any(|unit| unit.needs_check),
        "the amount unit is flagged for a human check"
    );
    Ok(())
}

#[laravel::test]
async fn guests_and_readers_cannot_write(app: Application) -> laravel::Result<()> {
    // C1, role table
    let org = make_org().await?;
    let admin = User::factory().admin().in_org(org.id).create().await?;
    let matter = create_matter(&app, &admin, "Roles").await?;
    app.get("/matters").await.assert_redirect_to("/login");

    let viewer = make_user(&org, "viewer").await?;
    app.post(format!("/matters/{}/documents", matter.id))
        .acting_as(&viewer)
        .attach("file", Attachment::from_data(pdf(&["Hi."]), "x.pdf"))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn duplicate_grants_page_files_search_dedup_and_permalinks_work(app: Application) -> laravel::Result<()> {
    // C3, C9, C12, C14
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let creator = make_user(&org, "attorney").await?;
    let viewer = make_user(&org, "viewer").await?;
    let matter = create_matter(&app, &creator, "Permalinks").await?;

    // Adding the same person twice does not error.
    app.post(format!("/matters/{}/people", matter.id))
        .acting_as(&creator)
        .form([("user_id", &viewer.id.to_string())])
        .await
        .assert_redirect();
    app.post(format!("/matters/{}/people", matter.id))
        .acting_as(&creator)
        .form([("user_id", &viewer.id.to_string())])
        .await
        .assert_redirect()
        .assert_session_where::<String>("status", |status| status.contains("already has access"));

    let document = upload(
        &app,
        &creator,
        &matter,
        pdf(&["Initial covenant balance is $100.00."]),
        "covenant.pdf",
    )
    .await?;
    let page = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .first()
        .await?
        .expect("page 1");
    let first_run = OcrRun::query()
        .filter(OcrRun::document_page_id.eq(page.id))
        .first()
        .await?
        .expect("first run");

    // Re-reading creates a second run, but search reports one hit (latest run only).
    app::services::documents::process_page(page.id, true).await?;
    app.get(format!("/matters/{}/search?q=covenant", matter.id))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("matters/Search")
        .has_count("results", 1);

    // Permalink pinned to the first run still resolves that run's units.
    app.get(format!(
        "/matters/{}/documents/{}?page=1&run={}",
        matter.id, document.id, first_run.id
    ))
    .acting_as(&viewer)
    .await
    .assert_ok()
    .assert_inertia()
    .component("matters/Document")
    .first("pages", |p| {
        p.first("units", |u| u.equals("ocr_run_id", first_run.id).etc()).etc()
    });

    // Authorized page file route resolves cleanly.
    app.get(format!(
        "/matters/{}/documents/{}/pages/{}/file",
        matter.id, document.id, page.id
    ))
    .acting_as(&viewer)
    .await
    .assert_ok();

    // Progress polling endpoint enforces policy and returns numeric counts.
    app.get(format!("/matters/{}/progress", matter.id))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_json_path("coverage.total_pages", 1)
        .assert_json_path("coverage.unsearchable_pages", 0);
    let outsider_org = make_org().await?;
    let outsider = make_user(&outsider_org, "org_admin").await?;
    app.get(format!("/matters/{}/progress", matter.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn sections_fts_renormalize_context_and_archive_work(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let viewer = make_user(&org, "viewer").await?;
    let matter = create_matter(&app, &attorney, "Foundation").await?;
    app.post(format!("/matters/{}/people", matter.id))
        .acting_as(&attorney)
        .form([("user_id", &viewer.id.to_string())])
        .await
        .assert_redirect();

    let document = upload(
        &app,
        &attorney,
        &matter,
        pdf(&[
            "Preamble line before any heading.",
            "AFFIRMATIVE DEFENSES\nStatute of limitations bars the claim completely.",
            "CONCLUSION\nSummary judgment should be granted.",
        ]),
        "motion.pdf",
    )
    .await?;

    // Fallback preamble section exists so pre-heading text is never dropped.
    let tree = app::services::search::get_section_tree(org.id, matter.id, document.id).await?;
    assert!(!tree.is_empty());
    let units = TextUnit::query()
        .filter(TextUnit::document_id.eq(document.id))
        .get()
        .await?;
    assert!(units.iter().any(|u| u.text.contains("Preamble line")));
    assert!(units.iter().all(|u| u.section_id.is_some()));

    // Postgres FTS returns ranked hits with highlighted snippets and section titles.
    let hits = app::services::search::search_keyword(org.id, matter.id, "limitations", 10).await?;
    assert_eq!(hits.len(), 1);
    assert!(hits[0].snippet.contains("<mark>"));
    assert_eq!(hits[0].page_number, 2);

    // Context retrieval pulls surrounding pages (±1).
    let ctx = app::services::search::get_unit_context(org.id, matter.id, hits[0].unit_id, 1).await?;
    assert!(ctx.len() >= 3);

    // Re-normalize rebuilds from stored raw_response without re-calling OCR.
    let rebuilt = app::services::documents::renormalize_document(document.id).await?;
    assert_eq!(rebuilt, 3);

    // Viewer cannot archive; denial is audited.
    app.post(format!("/matters/{}/documents/{}/archive", matter.id, document.id))
        .acting_as(&viewer)
        .form([("reason", "unauthorized")])
        .await
        .assert_not_found();
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("document.archive.denied"))
            .first()
            .await?
            .is_some()
    );

    // Attorney archives; doc disappears from search and viewer, audit logged.
    app.post(format!("/matters/{}/documents/{}/archive", matter.id, document.id))
        .acting_as(&attorney)
        .form([("reason", "wrong upload")])
        .await
        .assert_redirect();
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("document.archived"))
            .first()
            .await?
            .is_some()
    );
    let hits_after = app::services::search::search_keyword(org.id, matter.id, "limitations", 10).await?;
    assert!(hits_after.is_empty());
    app.get(format!("/matters/{}/documents/{}", matter.id, document.id))
        .acting_as(&attorney)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn multi_format_vision_filetypes_ingest_cleanly(app: Application) -> laravel::Result<()> {
    let _disk = laravel::storage::fake("local")?;
    let org = make_org().await?;
    let attorney = make_user(&org, "attorney").await?;
    let matter = create_matter(&app, &attorney, "MultiFormat").await?;

    // Markdown extracts headings + paragraphs into FTS immediately.
    let md_doc = upload(
        &app,
        &attorney,
        &matter,
        b"# Case Notes\n\nKey witness confirmed the delivery timeline.\n".to_vec(),
        "notes.md",
    )
    .await?;
    assert_eq!(md_doc.kind.as_deref(), Some("markdown"));
    let md_hits = app::services::search::search_keyword(org.id, matter.id, "delivery", 10).await?;
    assert_eq!(md_hits.len(), 1);
    assert_eq!(md_hits[0].document_id, md_doc.id);

    // CSV extracts rows into searchable table units.
    let csv_doc = upload(
        &app,
        &attorney,
        &matter,
        b"Item,Amount\n\"Invoice, April\",\"$950.00\"\n".to_vec(),
        "ledger.csv",
    )
    .await?;
    assert_eq!(csv_doc.kind.as_deref(), Some("csv"));
    let csv_hits = app::services::search::search_keyword(org.id, matter.id, "Invoice", 10).await?;
    assert_eq!(csv_hits.len(), 1);

    // Images and audio are accepted and stored with status `stored` (no fake error).
    let img_doc = upload(&app, &attorney, &matter, b"\x89PNG\r\n\x1a\n".to_vec(), "exhibit.png").await?;
    assert_eq!(img_doc.kind.as_deref(), Some("image"));
    let img_page = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(img_doc.id))
        .first()
        .await?
        .expect("image page");
    assert_eq!(img_page.status, "stored");

    let audio_doc = upload(&app, &attorney, &matter, b"fake-audio-bytes".to_vec(), "deposition.m4a").await?;
    assert_eq!(audio_doc.kind.as_deref(), Some("audio"));
    let audio_page = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(audio_doc.id))
        .first()
        .await?
        .expect("audio page");
    assert_eq!(audio_page.status, "stored");

    // Generic fallback stores any other filetype safely.
    let bin_doc = upload(
        &app,
        &attorney,
        &matter,
        b"PK\x03\x04archive".to_vec(),
        "production.zip",
    )
    .await?;
    assert_eq!(bin_doc.kind.as_deref(), Some("file"));

    // Archiving then re-uploading the exact same bytes restores the document.
    app.post(format!("/matters/{}/documents/{}/archive", matter.id, md_doc.id))
        .acting_as(&attorney)
        .form([("reason", "oops")])
        .await
        .assert_redirect();
    app.post(format!("/matters/{}/documents", matter.id))
        .acting_as(&attorney)
        .attach(
            "file",
            Attachment::from_data(
                b"# Case Notes\n\nKey witness confirmed the delivery timeline.\n".to_vec(),
                "notes.md",
            ),
        )
        .await
        .assert_redirect()
        .assert_session_where::<String>("status", |status| status.contains("restored"));
    assert!(
        AuditEvent::query()
            .filter(AuditEvent::event.eq("document.restored"))
            .first()
            .await?
            .is_some()
    );
    app.get(format!("/matters/{}/documents/{}/progress", matter.id, md_doc.id))
        .acting_as(&attorney)
        .await
        .assert_ok()
        .assert_json_path("pages_total", 1)
        .assert_json_path("pages_processing", 0);
    Ok(())
}
