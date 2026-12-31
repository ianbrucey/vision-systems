//! Document processing: read a page or 15-page chunk through the OCR
//! provider, build the `sections` TOC tree (with fallback preamble so
//! pre-heading captions are never dropped), store immutable `ocr_runs`
//! and `text_units`, and run cross-page paragraph joining once when a
//! document finishes (004-D04 + v2 foundation upgrade).

use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{Document, DocumentPage, OcrRun, Section, StoredFile, TextUnit};
use crate::services::ocr::{PageOcr, Provider, amounts_in_text};

/// Process a single page (used by Retry, C7, and single-page fallback when a
/// chunk hits an error). Idempotent unless `force` is set.
pub async fn process_page(page_id: Uuid, force: bool) -> laravel::Result<()> {
    let Some(page) = DocumentPage::find(page_id).await? else {
        return Ok(());
    };
    if !force && (page.status == "read" || page.status == "blank") {
        return Ok(());
    }
    let file = StoredFile::find_or_fail(page.file_id).await?;
    let bytes = storage::get_with_limit(&file.stored_path, 128 * 1024 * 1024).await?;
    let provider = Provider::from_env();
    process_one_page_with_bytes(page, &bytes, &provider).await?;
    finalize_if_ready(page_id_to_doc(page_id).await?).await?;
    Ok(())
}

async fn page_id_to_doc(page_id: Uuid) -> laravel::Result<Option<Uuid>> {
    Ok(DocumentPage::find(page_id).await?.map(|p| p.document_id))
}

/// Process an inclusive 1-based page range in one provider call (e.g. 15 pages
/// for DataLab `page_range` efficiency and intact `section_hierarchy`). If a
/// chunk call fails, falls back per-page so one bad page never sinks the chunk.
pub async fn process_range(document_id: Uuid, page_start: i32, page_end: i32, force: bool) -> laravel::Result<()> {
    let Some(document) = Document::find(document_id).await? else {
        return Ok(());
    };
    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .order_by(DocumentPage::page_number)
        .get()
        .await?;
    let targets: Vec<DocumentPage> = pages
        .into_iter()
        .filter(|p| p.page_number >= page_start && p.page_number <= page_end)
        .filter(|p| force || (p.status != "read" && p.status != "blank"))
        .collect();
    if targets.is_empty() {
        return Ok(());
    }

    let file = StoredFile::find_or_fail(document.file_id).await?;
    let bytes = storage::get_with_limit(&file.stored_path, 128 * 1024 * 1024).await?;
    let provider = Provider::from_env();

    // Mark active pages as processing up front.
    for mut page in targets.clone() {
        update!(page {
            status: "processing".to_string(),
            failure_reason: None::<String>
        })
        .await?;
    }

    match provider.read_range(&bytes, page_start, page_end).await {
        Ok(results) => {
            let mut section_cache = SectionBuilder::load(&document).await?;
            let by_page: HashMap<i32, PageOcr> = results.into_iter().map(|res| (res.page_number, res)).collect();
            for page in targets {
                match by_page.get(&page.page_number) {
                    Some(ocr) => {
                        persist_page_ocr(page, ocr, &provider, &mut section_cache).await?;
                    }
                    None => {
                        let mut page = page;
                        update!(page {
                            status: "failed".to_string(),
                            failure_reason: Some("No OCR result returned for page.".to_string()),
                        })
                        .await?;
                    }
                }
            }
            section_cache.flush_counts().await?;
        }
        Err(reason) => {
            // Do not amplify account-level errors (429 concurrency limit, 401 auth,
            // missing key) into 15× per-page calls. Only isolate per-page for content
            // errors (like a corrupt page or FIXTURE_FAIL).
            let is_account_error = reason.contains("(429)")
                || reason.contains("(401)")
                || reason.contains("(403)")
                || reason.contains("not configured")
                || reason.contains("Concurrency exceeded");
            if is_account_error {
                for mut page in targets {
                    update!(page {
                        status: "failed".to_string(),
                        failure_reason: Some(reason.clone()),
                    })
                    .await?;
                }
            } else {
                for page in targets {
                    process_one_page_with_bytes(page, &bytes, &provider).await?;
                }
            }
        }
    }

    finalize_if_ready(Some(document.id)).await?;
    Ok(())
}

async fn process_one_page_with_bytes(mut page: DocumentPage, bytes: &[u8], provider: &Provider) -> laravel::Result<()> {
    update!(page {
        status: "processing".to_string(),
        failure_reason: None::<String>
    })
    .await?;
    let ocr = match provider.read_page(bytes, page.page_number).await {
        Ok(ocr) => ocr,
        Err(reason) => {
            update!(page {
                status: "failed".to_string(),
                failure_reason: Some(reason)
            })
            .await?;
            return Ok(());
        }
    };
    let document = Document::find_or_fail(page.document_id).await?;
    let mut section_cache = SectionBuilder::load(&document).await?;
    persist_page_ocr(page, &ocr, provider, &mut section_cache).await?;
    section_cache.flush_counts().await?;
    Ok(())
}

async fn persist_page_ocr(
    mut page: DocumentPage,
    ocr: &PageOcr,
    provider: &Provider,
    sections: &mut SectionBuilder,
) -> laravel::Result<()> {
    let run = create!(OcrRun {
        document_page_id: page.id,
        provider: provider.name().to_string(),
        mode: provider.mode().to_string(),
        raw_response: Some(ocr.raw.clone()),
    })
    .await?;

    // Second-read comparison (A-3, C16).
    let primary_amounts = amounts_in_text(
        &ocr.units
            .iter()
            .map(|unit| unit.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let second_disagrees = !ocr.second_read_amounts.is_empty() && ocr.second_read_amounts != primary_amounts;

    for (index, unit) in ocr.units.iter().enumerate() {
        let section_id = sections.resolve_for_unit(page.page_number, unit).await?;
        create!(TextUnit {
            org_id: page.org_id,
            matter_id: page.matter_id,
            document_id: page.document_id,
            document_page_id: page.id,
            ocr_run_id: run.id,
            section_id: Some(section_id),
            sequence: index as i32 + 1,
            kind: unit.kind.clone(),
            text: unit.text.clone(),
            html_content: unit.html_content.clone(),
            external_ref: unit.external_ref.clone(),
            bbox: unit.bbox.clone(),
            confidence: unit.confidence,
            needs_check: second_disagrees && unit.text.contains('$'),
        })
        .await?;
        sections.record_unit(section_id, page.page_number);
    }

    let status = if ocr.units.is_empty() { "blank" } else { "read" };
    update!(page {
        status: status.to_string(),
        failure_reason: None::<String>
    })
    .await?;
    Ok(())
}

/// Re-normalize a document's latest stored `ocr_runs.raw_response` payloads
/// into fresh `sections` + `text_units` **without** re-calling or re-paying OCR.
/// Old `ocr_runs` and their units remain untouched (immutable history, C14).
pub async fn renormalize_document(document_id: Uuid) -> laravel::Result<usize> {
    let document = Document::find_or_fail(document_id).await?;
    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document.id))
        .order_by(DocumentPage::page_number)
        .get()
        .await?;
    let mut sections = SectionBuilder::load(&document).await?;
    let mut rebuilt = 0usize;
    for page in pages {
        let Some(run) = OcrRun::query()
            .filter(OcrRun::document_page_id.eq(page.id))
            .order_by(OcrRun::created_at.desc())
            .first()
            .await?
        else {
            continue;
        };
        let Some(raw) = run.raw_response.as_ref() else {
            continue;
        };
        let ocr = if run.provider == "datalab" {
            let wrapped = json!({ "children": [raw.clone()] });
            crate::services::ocr::parse_datalab_json(&wrapped, page.page_number, page.page_number)
                .ok()
                .and_then(|mut v| v.pop())
        } else {
            raw.get("text").and_then(Value::as_str).map(|text| PageOcr {
                page_number: page.page_number,
                units: crate::services::ocr::units_from_text(text),
                raw: raw.clone(),
                second_read_amounts: Vec::new(),
            })
        };
        let Some(ocr) = ocr else { continue };
        let provider = if run.provider == "datalab" {
            Provider::Datalab { api_key: String::new() }
        } else {
            Provider::Fixture
        };
        persist_page_ocr(page, &ocr, &provider, &mut sections).await?;
        rebuilt += 1;
    }
    sections.flush_counts().await?;
    join_cross_page_paragraphs(document.id).await?;
    Ok(rebuilt)
}

/// Run the cross-page join pass **once** after all pages for a document finish
/// (avoids O(n²) work across 100s-of-pages PDFs).
async fn finalize_if_ready(document_id: Option<Uuid>) -> laravel::Result<()> {
    let Some(document_id) = document_id else {
        return Ok(());
    };
    let still_active = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document_id))
        .filter(DocumentPage::status.eq("pending"))
        .count()
        .await?
        + DocumentPage::query()
            .filter(DocumentPage::document_id.eq(document_id))
            .filter(DocumentPage::status.eq("processing"))
            .count()
            .await?;
    if still_active == 0 {
        join_cross_page_paragraphs(document_id).await?;
    }
    Ok(())
}

/// Join a paragraph split across two pages (004-D10): when a page's last
/// unit (on its latest run) does not end a sentence and the next page's first
/// unit starts lower-case, both share one cross-page group (C15).
async fn join_cross_page_paragraphs(document_id: Uuid) -> laravel::Result<()> {
    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(document_id))
        .filter(DocumentPage::status.eq("read"))
        .order_by(DocumentPage::page_number)
        .get()
        .await?;
    for pair in pages.windows(2) {
        let (first_page, next_page) = (&pair[0], &pair[1]);
        if next_page.page_number != first_page.page_number + 1 {
            continue;
        }
        let Some(first_run) = latest_run_id(first_page.id).await? else {
            continue;
        };
        let Some(next_run) = latest_run_id(next_page.id).await? else {
            continue;
        };
        let mut first_units = TextUnit::query()
            .filter(TextUnit::document_page_id.eq(first_page.id))
            .filter(TextUnit::ocr_run_id.eq(first_run))
            .order_by(TextUnit::sequence)
            .get()
            .await?;
        let next_units = TextUnit::query()
            .filter(TextUnit::document_page_id.eq(next_page.id))
            .filter(TextUnit::ocr_run_id.eq(next_run))
            .order_by(TextUnit::sequence)
            .get()
            .await?;
        let (Some(mut last), Some(mut first)) = (first_units.pop(), next_units.first().cloned()) else {
            continue;
        };
        let ends_sentence = last.effective_text().trim_end().ends_with(['.', '!', '?', ':', ';']);
        let starts_lower = first.effective_text().chars().next().is_some_and(|c| c.is_lowercase());
        if ends_sentence || !starts_lower || last.cross_page_group.is_some() {
            continue;
        }
        let group = last.id;
        update!(last {
            cross_page_group: Some(group)
        })
        .await?;
        update!(first {
            cross_page_group: Some(group)
        })
        .await?;
    }
    Ok(())
}

async fn latest_run_id(page_id: Uuid) -> laravel::Result<Option<Uuid>> {
    Ok(OcrRun::query()
        .filter(OcrRun::document_page_id.eq(page_id))
        .order_by(OcrRun::created_at.desc())
        .first()
        .await?
        .map(|run| run.id))
}

/// Maintains a document's `sections` TOC tree during normalization.
/// Always creates a fallback root/preamble section (level 0) so pre-heading
/// blocks such as page-1 court captions are **never** silently dropped.
struct SectionBuilder {
    org_id: Uuid,
    matter_id: Uuid,
    document_id: Uuid,
    root_id: Uuid,
    current_id: Uuid,
    by_ref: HashMap<String, Uuid>,
    titles: HashMap<Uuid, String>,
    counts: HashMap<Uuid, i32>,
    page_ends: HashMap<Uuid, i32>,
}

impl SectionBuilder {
    async fn load(document: &Document) -> laravel::Result<Self> {
        let existing = Section::query()
            .filter(Section::document_id.eq(document.id))
            .order_by(Section::page_start)
            .get()
            .await?;

        let mut by_ref = HashMap::new();
        let mut titles = HashMap::new();
        let mut counts = HashMap::new();
        let mut page_ends = HashMap::new();
        let mut root_id = None;
        let mut current_id = None;

        for sec in existing {
            if sec.heading_level == 0 && root_id.is_none() {
                root_id = Some(sec.id);
            }
            if let Some(ext) = sec.external_ref.as_deref() {
                by_ref.insert(ext.to_string(), sec.id);
            }
            titles.insert(sec.id, sec.title.clone());
            counts.insert(sec.id, sec.block_count);
            if let Some(pe) = sec.page_end {
                page_ends.insert(sec.id, pe);
            }
            current_id = Some(sec.id);
        }

        let root_id = match root_id {
            Some(id) => id,
            None => {
                let root = create!(Section {
                    org_id: document.org_id,
                    matter_id: document.matter_id,
                    document_id: document.id,
                    heading_level: 0,
                    title: document.title.clone(),
                    page_start: document.page_start,
                    page_end: Some(document.page_start),
                    heading_chain: json!([document.title.clone()]),
                })
                .await?;
                titles.insert(root.id, root.title.clone());
                counts.insert(root.id, 0);
                page_ends.insert(root.id, document.page_start);
                root.id
            }
        };

        Ok(Self {
            org_id: document.org_id,
            matter_id: document.matter_id,
            document_id: document.id,
            root_id,
            current_id: current_id.unwrap_or(root_id),
            by_ref,
            titles,
            counts,
            page_ends,
        })
    }

    async fn resolve_for_unit(
        &mut self,
        page_number: i32,
        unit: &crate::services::ocr::UnitDraft,
    ) -> laravel::Result<Uuid> {
        if unit.kind == "heading" {
            if let Some(ext) = unit.external_ref.as_deref()
                && let Some(&existing) = self.by_ref.get(ext)
            {
                self.current_id = existing;
                return Ok(existing);
            }
            let level = unit.section_hierarchy.keys().max().copied().unwrap_or(1).clamp(1, 6) as i32;
            let parent_id = if level > 1 {
                unit.section_hierarchy
                    .get(&((level - 1) as u8))
                    .and_then(|r| self.by_ref.get(r).copied())
                    .or(Some(self.root_id))
            } else {
                Some(self.root_id)
            };
            let mut chain: Vec<String> = Vec::new();
            for lvl in 1..level {
                if let Some(r) = unit.section_hierarchy.get(&(lvl as u8))
                    && let Some(pid) = self.by_ref.get(r)
                    && let Some(t) = self.titles.get(pid)
                {
                    chain.push(t.clone());
                }
            }
            let title = unit.text.chars().take(240).collect::<String>();
            chain.push(title.clone());
            let sec = create!(Section {
                org_id: self.org_id,
                matter_id: self.matter_id,
                document_id: self.document_id,
                parent_id,
                external_ref: unit.external_ref.clone(),
                heading_level: level,
                title,
                page_start: page_number,
                page_end: Some(page_number),
                heading_chain: json!(chain),
            })
            .await?;
            if let Some(ext) = sec.external_ref.as_deref() {
                self.by_ref.insert(ext.to_string(), sec.id);
            }
            self.titles.insert(sec.id, sec.title.clone());
            self.counts.insert(sec.id, 0);
            self.page_ends.insert(sec.id, page_number);
            self.current_id = sec.id;
            return Ok(sec.id);
        }

        // Attach non-heading block to deepest known hierarchy ref, else current section, else root.
        for lvl in (1..=6u8).rev() {
            if let Some(r) = unit.section_hierarchy.get(&lvl)
                && let Some(&sid) = self.by_ref.get(r)
            {
                self.current_id = sid;
                return Ok(sid);
            }
        }
        Ok(self.current_id)
    }

    fn record_unit(&mut self, section_id: Uuid, page_number: i32) {
        *self.counts.entry(section_id).or_insert(0) += 1;
        let end = self.page_ends.entry(section_id).or_insert(page_number);
        if page_number > *end {
            *end = page_number;
        }
    }

    async fn flush_counts(&self) -> laravel::Result<()> {
        for (&section_id, &block_count) in &self.counts {
            let Some(mut sec) = Section::find(section_id).await? else {
                continue;
            };
            let page_end = self.page_ends.get(&section_id).copied().or(sec.page_end);
            update!(sec { block_count, page_end }).await?;
        }
        Ok(())
    }
}
