# Progress: live intake walkthrough and UX/OCR audit

Date: 2026-12-30. Branch: `feat/document-intake`.

## Done

- Live polling fix shipped on `Show.tsx` with `GET /matters/{matter}/progress`
  (returns numeric counts only; enforces `MatterPolicy::view` + denial audit;
  avoids flooding `matter.viewed`). File input ref now clears after upload.
  Verified: `documents_intake` 10/10, clippy clean, `types:check` and `npm run build` green.
- Ian uploaded two real court PDFs locally (55 pages total: 18 pp + 37 pp);
  all 55 processed **100% locally** via the `fixture` (`lopdf`) reader
  (`OCR_PROVIDER` is unset in `.env`; 0 calls sent to Datalab; 31 audit events total).
- Produced browser-ready audit:
  [intake-ux-audit-2026-12-30.html](/Users/ianbruce/code/vision-systems/docs/intake-ux-audit-2026-12-30.html)
  covering every UX issue Ian raised, ranked P0 → P3, how "reading"/OCR and
  storage work today, multi-format intake proposal, and phased next steps.

## Critical bugs & gaps found during live testing

1. **P0 — 1-char `text_units` explosion:** `lopdf::extract_text` inserted
   per-character newlines on Ian's PDFs, and `units_from_text()` splits on every
   `\n` → **42,807 `text_units` across 55 pages** (up to 1,277/page, avg **1 char**).
2. **P0 — `datalab_read` incomplete:** sends full PDF instead of a single split
   page, ignores real blocks/`word_bboxes`/word confidence, invents even boxes,
   omits `lite` second read, and drops checkbox states.
3. **P0 — Navigation trapped in document viewer:** only a tiny muted link back
   to the matter; needs persistent Back/breadcrumb/Close-pane bar and sidebar tree.
4. **P1 — No remove/archive/trash path** for uploaded documents.
5. **P1 — PDF-only intake:** needs store-first + pluggable pipelines for Word,
   spreadsheets, audio transcription, images, emails, and store-only files.
6. **P1 — Viewer layout defects:** placeholder `p.1`/`p.2` buttons instead of
   real thumbnails, stretched grid cell + caption bar below iframe, highlight
   overlay positioned on outer `<section>` instead of page viewport.
7. **P2 — Misleading coverage copy:** labels `pending`/`processing` pages as
   "could not be searched".
8. **P2 — No live updates inside `Document.tsx`** when opened mid-processing.
9. **P3 — O(n²) per-page job cost:** reloads full PDF and runs cross-page join
   after every single page (~0.5–1.7 s/page even offline).

## Waiting on Ian (stop gates before next code pass)

- Soft-delete / Archive & Trash rule for documents (vs. holds/disposition).
- **004-O01:** whether real case material may go to Datalab / cloud transcription.
- Multi-format intake priority order.
- Approval of the next-step plan (Phase B mockup + fixes first).

## Running locally

- App still running via `npm run dev` (`http://localhost:8000`, queue worker, Vite).
- Local admin created: `ian.b@justicequest.pro` (`Justice Quest`, `org_admin`).
- Nothing committed or merged to `main`.
