# Domain knowledge: `/Users/ianbruce/code/vision` document intake prototype

Reviewed read-only on 2026-12-30. Key files inspected:
- `backend/schemas/001_core.sql`
- `backend/ingestion/dispatcher.py`
- `backend/ingestion/worker.py`
- `backend/ingestion/storage.py`
- `backend/search/__init__.py`

## What worked well (adopted into `vision-systems`)

1. **DataLab structured JSON (`output_format="json"`, `paginate=True`)**
   Returns `children` (pages) → `children` (blocks), each with `id`
   (`/page/116/Text/6`), `block_type` (`SectionHeader`, `Text`, `Table`, etc.),
   `html` (preserves tables and `<input type="checkbox">` states), `bbox`
   (`[x1, y1, x2, y2]`), and `section_hierarchy` (`{"1": "<id>", ...}`).
2. **Two-pass `documents → sections → blocks` normalization**
   Pass 1 builds the `sections` TOC tree (`parent_id`, `heading_level`, `title`,
   `page_start`, `page_end`, denormalized `heading_chain` array). Pass 2 assigns
   every block to its section with `html_content` + stripped `text_content`.
3. **Raw JSON archival + `ingest_datalab_json()` re-normalization**
   Saving raw DataLab JSON lets normalization improve without re-running or
   re-paying for OCR.
4. **Postgres FTS + structural retrieval**
   `GENERATED ALWAYS AS (to_tsvector('english', coalesce(...))) STORED` + GIN
   index, `ts_rank`, `ts_headline`, trigram title lookup, `get_blocks_in_section`,
   and `get_block_context (±N)`. No extra search service required.
5. **Explicit `citations` link table**
   Links extracted facts/allegations/claims back to concrete block IDs, exact
   verbatim quotes, and page numbers (foundation for Battle-Sim Stage 8–9/14).

## What NOT to copy (keep `vision-systems`' stronger model)

1. **Silent dropping of pre-heading blocks:** `dispatcher.py:372` runs
   `if section_id is None: continue`, dropping court captions and page-1 headers
   that appear before the first `SectionHeader`. Always create a fallback
   root/preamble section.
2. **Whole-document blocking OCR:** `vision` marks the entire document
   `complete`/`failed` in one poll (`max_polls=600`). Keep `document_pages`
   per-page status + coverage and use 15-page chunks with single-page retry.
3. **No `ocr_runs` versioning or `corrected_text`:** keep immutable runs and
   side-by-side corrections so old excerpt citations never break (C10, C14).
4. **No row-level tenant keys or authorized handlers:** `vision` uses presigned
   MinIO URLs and unscoped `blocks` queries. Keep denormalized `org_id`/`matter_id`,
   `MatterPolicy` (404 denials), and `AuditLogger`.
5. **Destroying original `.docx` on upload:** `vision` unlinks the original after
   LibreOffice conversion. Always keep original bytes untouched in `files`.
6. **`UNIQUE (case_id, name)` instead of SHA-256 dedupe:** keep per-matter
   SHA-256 deduplication.
