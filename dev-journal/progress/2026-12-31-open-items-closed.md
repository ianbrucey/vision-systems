# Progress: Spec 004 open items closed

Date: 2026-12-31. Branch: `feat/document-intake`.

## Done

- **Restore-on-reupload for archived files:** re-uploading the exact same
  SHA-256 bytes of an archived document restores it instead of dead-ending on
  the unique constraint, logging `document.restored` through `AuditLogger`.
- **Server-rendered PDF page thumbnails (`GET .../pages/{document_page}/thumb`):**
  cached in private storage under `matters/{matter}/thumbs/{file}/{page}.png`,
  authorized via `MatterPolicy::view`. Uses `pdftoppm` when installed (Linux)
  and falls back to macOS `qlmanage -t` (built-in on macOS).
- **Live viewer progress endpoint (`GET .../documents/{document}/progress`):**
  counts-only JSON response, authorized via `MatterPolicy::view`, avoids
  flooding `document.viewed`.
- **Rebuilt `resources/js/pages/matters/Document.tsx`:**
  - Persistent header bar with explicit `← [Matter]` button, breadcrumb, file
    kind pill, **Sections (N)** TOC toggle, **Download**, and **Remove**.
  - Real PNG thumbnails with status dots (falls back gracefully to `p.N` on
    non-PDFs or render failure).
  - Dedicated PDF viewport wrapper so highlight boxes stay strictly over the
    page area (no more stray boxes over captions).
  - Collapsible Table of Contents panel jumping straight to any section's page.
  - Format-aware original pane: PDF `<iframe>`, image `<img>`, audio `<audio>`
    player synced to clickable `[MM:SS]` transcript segments, and clean stored
    card for passthrough files.
  - Live polling inside the viewer when opened mid-processing (`router.reload`
    only when page status counts change).
- **Re-normalized local test PDFs (`cargo run -- documents:renormalize`):**
  added `src/console/renormalize_documents.rs` and ran it locally:
  - `PLAINTIFF'S FIRST SET OF WRITTEN DISCOVERY` (18 pp): **50 blocks**, avg 368 chars, 2 sections.
  - `PLAINTIFF'S MOTION TO COMPEL DISCOVERY RESPONSES-1` (37 pp): **155 blocks**, avg 245 chars, 12 sections.
  - Down from **42,807 1-char rows** → **205 real paragraph blocks** across **15 sections**.
- **Mistral & multi-format processors verified in repo:** `src/services/mistral.rs`
  (`voxtral-mini-latest` + `pixtral-large-latest`), `src/services/intake.rs`
  (Markdown/CSV/DOCX/XLSX/LibreOffice `.doc`), `src/jobs/process_media_document.rs`.

## Gates

- `cargo test`: **76 passed, 0 failed** (9 unit + 12 `documents_intake` + 55 existing).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `npm run types:check`: clean.
- `npm run build`: green.
- Dev server running via `npm run dev` (`http://localhost:8000`).

## Still left to Ian / deploy

- Add provider flags to `.env` when ready for live cloud calls (both API keys
  are already in `.env`, gated by **004-O01**):
  `OCR_PROVIDER=datalab`, `AUDIO_PROVIDER=mistral`, `VISION_PROVIDER=mistral`.
- Optional: `lite` second-read pass on DataLab (current `fixture` second read
  works offline).
- Browser visual check at 390px and desktop.
- Everything remains uncommitted on `feat/document-intake` (no merge without
  Ian's go-ahead).
- Staging deploy: verify `qpdf` + `pdftoppm` on `lax` and add a queue worker.
