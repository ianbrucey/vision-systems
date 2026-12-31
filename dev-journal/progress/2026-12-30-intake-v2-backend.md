# Progress: Spec 004 PDF intake backend foundation upgrade (v2)

Date: 2026-12-30. Branch: `feat/document-intake`.

## Done

- Reviewed `/Users/ianbruce/code/vision` (read-only) and documented what to
  adopt vs. avoid in
  [vision-prototype-intake.md](/Users/ianbruce/code/vision-systems/dev-journal/domain-knowledge/vision-prototype-intake.md).
- Wrote the approved v2 schema & pipeline delta:
  [02-schema-delta-v2.md](/Users/ianbruce/code/vision-systems/specs/004-document-intake/02-schema-delta-v2.md).
- Added and ran forward-only migration
  `database/migrations/0001_01_01_000011_upgrade_document_intake_structure.rs`:
  - `documents`: `archived_at`, `archived_by`, `archive_reason` (soft-delete).
  - `sections`: hierarchical TOC tree (`parent_id`, `heading_level`,
    `heading_chain`, `external_ref`, generated `title_tsv` + GIN, optional
    `pg_trgm`).
  - `text_units`: `section_id`, `html_content`, `external_ref`, generated
    `text_tsv` (`coalesce(corrected_text, text, '')`) + GIN.
- Updated `src/models/document.rs` and `src/models/mod.rs` with `Section`,
  archive fields on `Document`, and structural/HTML fields on `TextUnit`.
- Rebuilt `src/services/ocr.rs`:
  - Structured DataLab JSON contract (`output_format=json`, `paginate=true`,
    `mode=balanced`, `extras=exact_transcription,word_bboxes`) with async
    `request_check_url` polling and 0-based `page_range` chunking (gated by
    `OCR_PROVIDER=datalab`, 004-O01 unchanged).
  - `parse_datalab_json` extracts real `bbox`, `block_type`, `html_content`,
    `external_ref`, `section_hierarchy`, and derived word confidence;
    `strip_html` preserves checkbox ticked state (`[x]` / `[ ]`).
  - Fixed local `fixture` reader's glyph-split newline bug via
    `reconstruct_paragraphs()` (no more 1-char `text_units` explosion).
- Upgraded `src/services/documents.rs` and added
  `src/jobs/process_document_chunk.rs`:
  - Uploads dispatch 15-page `ProcessDocumentChunk` jobs (with automatic
    per-page fallback on error so bad pages isolate cleanly, C7).
  - `SectionBuilder` always creates a fallback root/preamble section so
    pre-heading captions are never dropped.
  - `renormalize_document(document_id)` rebuilds `sections` + `text_units`
    from stored `ocr_runs.raw_response` without re-calling OCR.
  - `finalize_if_ready()` runs `join_cross_page_paragraphs()` **once** after all
    pages complete (eliminating O(n²) cost).
- Added `src/services/search.rs` with Postgres FTS (`text_tsv`, `ts_rank`,
  `ts_headline`, `ILIKE` fallback) strictly scoped by `org_id`, `matter_id`,
  non-archived documents, and latest `ocr_run_id` per page, plus
  `get_section_tree`, `get_units_in_section`, and `get_unit_context`.
- Wired `POST /matters/{matter}/documents/{document}/archive` (authorized via
  `MatterPolicy::write`, audited as `document.archived` / `.denied`) and
  separated `reading_pages` from `failed_pages` in `Show.tsx` and `Search.tsx`.

## Gates

- `cargo run -- migrate`: applied `0001_01_01_000011_upgrade_document_intake_structure`.
- `cargo test`: **69 passed, 0 failed** (3 OCR unit tests + 11 `documents_intake`
  tests + 55 existing tests).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `npm run types:check`: clean.
- `npm run build`: green.

## Next

- Redesign the frontend intake & document viewer panes (mockup first per
  planning protocol): persistent Back/breadcrumb/Close-pane bar, real rendered
  page thumbnails, section TOC panel, Archive/Remove button, live updates
  inside `Document.tsx`, and properly scoped highlight overlay.
- Decide **004-O01** (whether real case material may go to Datalab's cloud) and
  test the new DataLab JSON pipeline on a synthetic PDF when ready.
- Optional: re-normalize the 2 local test PDFs so their 42,807 old 1-char rows
  are superseded by reconstructed paragraphs (or re-upload them fresh).
- Everything remains uncommitted on `feat/document-intake`.
