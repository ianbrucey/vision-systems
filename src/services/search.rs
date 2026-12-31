//! Postgres FTS + structural retrieval primitives (adapted from
//! `/Users/ianbruce/code/vision/backend/search/__init__.py` with strict
//! `org_id` + `matter_id` scoping, non-archived filtering, and latest
//! `ocr_run_id` selection per page).

use laravel::db;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::Value;

use crate::models::{DocumentPage, Section, TextUnit};

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub unit_id: Uuid,
    pub document_id: Uuid,
    pub document_title: String,
    pub page_id: Uuid,
    pub page_number: i32,
    pub ocr_run_id: Uuid,
    pub section_id: Option<Uuid>,
    pub section_title: Option<String>,
    pub text: String,
    pub snippet: String,
    pub rank: f64,
}

/// Full-text keyword search over `text_units.text_tsv` (which indexes
/// `coalesce(corrected_text, text)`). Scoped to `org_id`, `matter_id`,
/// non-archived documents, and each page's latest `ocr_run_id`.
pub async fn search_keyword(org_id: Uuid, matter_id: Uuid, query: &str, limit: i64) -> laravel::Result<Vec<SearchHit>> {
    let term = query.trim();
    if term.is_empty() {
        return Ok(Vec::new());
    }

    let limit = limit.clamp(1, 200);
    let rows = db::query!(
        "WITH latest_runs AS (
             SELECT DISTINCT ON (document_page_id)
                 document_page_id, id AS ocr_run_id
             FROM ocr_runs
             ORDER BY document_page_id, created_at DESC, id DESC
         )
         SELECT
             tu.id AS unit_id,
             tu.document_id,
             d.title AS document_title,
             tu.document_page_id AS page_id,
             dp.page_number,
             tu.ocr_run_id,
             tu.section_id,
             s.title AS section_title,
             coalesce(tu.corrected_text, tu.text) AS text,
             ts_headline(
                 'english',
                 coalesce(tu.corrected_text, tu.text),
                 plainto_tsquery('english', {term}),
                 'MaxWords=40, MinWords=10, StartSel=<mark>, StopSel=</mark>'
             ) AS snippet,
             ts_rank(tu.text_tsv, plainto_tsquery('english', {term}))::float8 AS rank
         FROM text_units tu
         JOIN latest_runs lr
             ON lr.document_page_id = tu.document_page_id
            AND lr.ocr_run_id = tu.ocr_run_id
         JOIN document_pages dp ON dp.id = tu.document_page_id
         JOIN documents d ON d.id = tu.document_id
         LEFT JOIN sections s ON s.id = tu.section_id
         WHERE tu.org_id = {org_id}
           AND tu.matter_id = {matter_id}
           AND d.archived_at IS NULL
           AND (
               tu.text_tsv @@ plainto_tsquery('english', {term})
               OR coalesce(tu.corrected_text, tu.text) ILIKE '%' || {term} || '%'
           )
         ORDER BY rank DESC, dp.page_number ASC, tu.sequence ASC
         LIMIT {limit}"
    )
    .select()
    .await?;

    let mut hits = Vec::with_capacity(rows.len());
    for row in rows {
        hits.push(SearchHit {
            unit_id: row.try_get("unit_id")?,
            document_id: row.try_get("document_id")?,
            document_title: row.try_get("document_title")?,
            page_id: row.try_get("page_id")?,
            page_number: row.try_get("page_number")?,
            ocr_run_id: row.try_get("ocr_run_id")?,
            section_id: row.try_get("section_id")?,
            section_title: row.try_get("section_title")?,
            text: row.try_get("text")?,
            snippet: row.try_get("snippet")?,
            rank: row.try_get("rank")?,
        });
    }
    Ok(hits)
}

/// Return a document's ordered table-of-contents sections.
pub async fn get_section_tree(org_id: Uuid, matter_id: Uuid, document_id: Uuid) -> laravel::Result<Vec<Value>> {
    let sections = Section::query()
        .filter(Section::org_id.eq(org_id))
        .filter(Section::matter_id.eq(matter_id))
        .filter(Section::document_id.eq(document_id))
        .order_by(Section::page_start)
        .get()
        .await?;
    Ok(sections
        .into_iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "parent_id": s.parent_id,
                "heading_level": s.heading_level,
                "title": s.title,
                "page_start": s.page_start,
                "page_end": s.page_end,
                "block_count": s.block_count,
                "heading_chain": s.heading_chain,
            })
        })
        .collect())
}

/// Return units inside one section (latest run per page), for structural reading.
pub async fn get_units_in_section(
    org_id: Uuid,
    matter_id: Uuid,
    section_id: Uuid,
    limit: usize,
) -> laravel::Result<Vec<TextUnit>> {
    let units = TextUnit::query()
        .filter(TextUnit::org_id.eq(org_id))
        .filter(TextUnit::matter_id.eq(matter_id))
        .filter(TextUnit::section_id.eq(section_id))
        .order_by(TextUnit::sequence)
        .get()
        .await?;
    Ok(units.into_iter().take(limit.clamp(1, 500)).collect())
}

/// Return a unit plus surrounding pages (`±page_window`) so Ross reads in context.
pub async fn get_unit_context(
    org_id: Uuid,
    matter_id: Uuid,
    unit_id: Uuid,
    page_window: i32,
) -> laravel::Result<Vec<TextUnit>> {
    let Some(target) = TextUnit::find(unit_id).await? else {
        return Ok(Vec::new());
    };
    if target.org_id != org_id || target.matter_id != matter_id {
        return Ok(Vec::new());
    }
    let page = DocumentPage::find_or_fail(target.document_page_id).await?;
    let pages = DocumentPage::query()
        .filter(DocumentPage::document_id.eq(target.document_id))
        .get()
        .await?;
    let page_ids: std::collections::HashSet<Uuid> = pages
        .into_iter()
        .filter(|p| p.page_number >= page.page_number - page_window && p.page_number <= page.page_number + page_window)
        .map(|p| p.id)
        .collect();
    let units = TextUnit::query()
        .filter(TextUnit::org_id.eq(org_id))
        .filter(TextUnit::matter_id.eq(matter_id))
        .filter(TextUnit::document_id.eq(target.document_id))
        .order_by(TextUnit::sequence)
        .get()
        .await?;
    Ok(units
        .into_iter()
        .filter(|u| page_ids.contains(&u.document_page_id))
        .collect())
}
