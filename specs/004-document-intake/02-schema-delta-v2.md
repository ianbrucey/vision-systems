# 004 - PDF Intake Foundation Upgrade (v2) - Schema & Pipeline Delta

**Status:** APPROVED by Ian, 2026-12-30 ("write up the spec, journal your findings and get to work").
**Builds on:** `00-brief.md` (approved 2026-12-28), `02-schema-delta.md`, and the
read-only archaeology of `/Users/ianbruce/code/vision` (recorded in
`dev-journal/domain-knowledge/vision-prototype-intake.md`).

**Why:** Live testing with real court PDFs (55 pages) uncovered:
1. The local `fixture` reader emitted per-character newlines → 42,807 1-char `text_units`.
2. `datalab_read` was only a markdown skeleton (sent whole PDF, faked bboxes, ignored blocks).
3. Search used a linear Rust `.contains()` scan instead of Postgres FTS + structural retrieval.
4. No `sections` TOC tree for Ross, no way to re-normalize raw OCR JSON, no soft-delete/archive.
5. Per-page jobs re-ran cross-page joins after every page (O(n²) cost on 100s-of-pages files).

## Schema delta — Migration `0011_upgrade_document_intake_structure.rs` (forward-only)

### `documents` (alter)

| Column | Type | Notes |
|---|---|---|
| `archived_at` | timestamp, nullable | Soft-delete / intake removal. Active lists and search exclude archived rows |
| `archived_by` | bigint FK → users, nullable | Who removed it; paired with `document.archived` audit event |
| `archive_reason` | text, nullable | Optional human reason. Future legal holds will block archiving |

Index: `(matter_id, archived_at)`.

### `sections` (new)

Hierarchical table of contents per document, built from DataLab's `section_hierarchy`
and `SectionHeader` blocks (or headings from `fixture`), **always with a fallback
root/preamble section** so pre-heading blocks (e.g., page-1 court captions) are
never dropped.

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `org_id`, `matter_id`, `document_id` | uuid FKs | Denormalized tenant/scope keys |
| `parent_id` | uuid FK → sections, nullable | Tree parent |
| `external_ref` | string, nullable | DataLab ID (e.g., `/page/0/SectionHeader/1`) |
| `heading_level` | integer, default 0 | 0 = root/preamble, 1–6 = heading level |
| `title` | string | Section title (stripped plain text) |
| `page_start` | integer | First page (1-based) |
| `page_end` | integer, nullable | Last page (1-based) |
| `block_count` | integer, default 0 | Units directly in this section |
| `heading_chain` | jsonb, default `[]` | Array of ancestor titles for fast breadcrumbs without recursive CTEs |
| `title_tsv` | tsvector (generated, stored) | Postgres FTS over `title`, GIN-indexed |
| `created_at` / `updated_at` | timestamps | |

Indexes: `(document_id, page_start)`, GIN on `title_tsv`, GIN trigram on `title` (when `pg_trgm` is enabled).

### `text_units` (alter)

| Column | Type | Notes |
|---|---|---|
| `section_id` | uuid FK → sections, nullable | Always populated during normalization (falls back to preamble section) |
| `html_content` | text, nullable | Raw HTML from DataLab (preserves tables, checkboxes, inline formatting) |
| `external_ref` | string, nullable | Canonical DataLab block ID (e.g., `/page/116/Text/6`) |
| `text_tsv` | tsvector (generated, stored) | `to_tsvector('english', coalesce(corrected_text, text))`, GIN-indexed |

## OCR & pipeline changes

1. **DataLab JSON contract (`src/services/ocr.rs`):**
   - `output_format = "json"`, `paginate = true`, `mode = "balanced"`, `extras = "exact_transcription,word_bboxes"`.
   - Submit via `POST https://www.datalab.to/api/v1/convert`, then async poll `request_check_url` until `status == "complete"`.
   - Accepts optional `page_range` (0-based comma-separated pages for DataLab, e.g. `"0-14"` for a 15-page chunk).
   - **004-O01 gate unchanged:** default provider remains `fixture`; `datalab` only runs when `OCR_PROVIDER=datalab` is explicitly set (synthetic material only until Ian rules on real case files).
2. **Two-pass normalization + `renormalize(ocr_run_id)`:**
   - Pass 1 creates the `sections` tree (plus fallback root/preamble section — never drops orphan blocks).
   - Pass 2 creates `text_units` with real `bbox` (normalized 0..1), `block_type` → `kind`, `html_content`, stripped plain `text`, `external_ref`, `section_id`, and derived word confidence when present.
   - `ocr_runs.raw_response` keeps the full JSON payload so `renormalize` can rebuild sections/units without re-paying OCR.
   - **Local `fixture` fix:** reconstructs lines and paragraphs from `lopdf` output (merges single-character/glyph-split lines cleanly) so offline intake yields realistic paragraphs instead of 1-char rows.
3. **Chunked batch jobs + single finalize pass:**
   - Initial upload dispatches **15-page chunk jobs** (`ProcessDocumentChunk { document_id, page_start, page_end, force }`) so 100s-of-pages PDFs keep `section_hierarchy`, reduce overhead, and stay resumable.
   - Individual failed pages still use `ProcessDocumentPage { page_id, force: true }` (single-page retry, C7).
   - `join_cross_page_paragraphs(document_id)` runs **once** at the end of a document's processing (when no pages remain `pending`/`processing`), eliminating O(n²) work.
4. **Postgres FTS + structural retrieval (`src/services/search.rs`):**
   - Keyword search runs SQL `text_tsv @@ plainto_tsquery('english', $q)` with `ts_rank` and `ts_headline` snippets, scoped to `org_id` + `matter_id`, non-archived documents, and each page's latest `ocr_run_id`.
   - Retrieval primitives for Ross: `search_keyword`, `get_section_tree`, `get_units_in_section`, `get_unit_context(±N)`.
5. **Document Archive (soft-delete):**
   - `POST /matters/{matter}/documents/{document}/archive` (authorized via `MatterPolicy::write`, audited as `document.archived` / `document.archive.denied`).
   - Excludes archived documents from active matter views and search while preserving files, runs, and audit history.
