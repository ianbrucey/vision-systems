# Progress: live Datalab & Mistral fixes, multi-file upload, and merge to main

Date: 2026-12-31. Branch: `feat/document-intake` → merged to `main`.

## Done

- **Live provider flags enabled locally** in `.env`: `OCR_PROVIDER=datalab`,
  `AUDIO_PROVIDER=mistral`, `VISION_PROVIDER=mistral` (both `DATALAB_API_KEY`
  and `MISTRAL_API_KEY` present; `.env` stays untracked).
- **Multi-file upload (`resources/js/pages/matters/Show.tsx`):**
  enabled `multiple` on the file picker, sequential per-file uploads with
  live progress (`Uploading X of Y: filename…`), selected-file list, and clean
  reset.
- **Datalab OCR fixes (`src/services/ocr.rs`, `src/services/documents.rs`):**
  - Read official `docs.datalab.to` docs (recorded in
    `dev-journal/domain-knowledge/datalab-ocr.md`): free-tier limit is 25
    concurrent requests; `exact_transcription` and `word_bboxes` are top-level
    boolean form fields, NOT entries inside `extras`.
  - Moved `exact_transcription=true` and `word_bboxes=true` to top-level form
    fields and set `extras=table_cell_bboxes,extract_links`.
  - Added HTTP status + `success: false` checking with real error surfacing
    (`error` / `detail` / `message`), `429`/`503` exponential backoff
    (`10s, 20s, 35s`), bumped `CHUNK_PAGES` to `25`, and parsed inline
    `<span data-confidence="...">` word confidences.
  - Stopped amplifying account-level errors (`429`, `401`, `403`, missing key)
    into per-page fallback calls.
- **Restore-and-requeue fix (`src/http/handlers/documents.rs`):**
  re-uploading the SHA-256 bytes of an archived PDF that still has `failed`
  pages now resets them to `pending` and re-dispatches chunk OCR jobs.
- **Mistral transcription & vision fixes (`src/services/mistral.rs`):**
  - Switched `/v1/audio/transcriptions` from `application/json` to
    `multipart/form-data` (`.form(...)`) per Mistral's API spec.
  - Added HTTP status + real error surfacing on all 3 audio endpoints and
    `pixtral-large` vision, and treated empty transcript output as an explicit
    failure instead of silently saving `stored`.
- **Previously landed on this branch (2026-12-30 to 2026-12-31):**
  migration `0011` (`sections`, `text_units` FTS/HTML/`external_ref`, document
  archive columns), `renormalize_document` + `documents:renormalize` command
  (rebuilt local test PDFs from 42,807 1-char rows → 205 real blocks),
  multi-format intake (`src/services/intake.rs`), server-side PDF thumbnails
  (`pdftoppm` / macOS `qlmanage -t`), rebuilt `Document.tsx` viewer with TOC +
  live polling + Back/Remove bar, and `README.md` product intention update.

## Verification

- Full gate run performed before committing and merging to `main`.

## Open / next

- Live verification of re-uploaded `peterPan.mp3` (Mistral `voxtral-mini`) and
  Datalab OCR on active PDFs once 25-concurrent slot clears.
- **004-O01** policy decision on sending real case material to cloud APIs.
- Browser visual check at 390px mobile width.
- Staging deploy: verify `qpdf` and `pdftoppm` on `lax`, add queue worker.
- Product intention section 10 (`[P]`) and section 11 (`[O]`) rulings.
