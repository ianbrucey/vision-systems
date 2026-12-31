# Progress: README product intention update and Spec 004 document intake finish

Date: 2026-12-30. Branch: `feat/document-intake`.

## Done

- Updated `README.md` with the decided product intention from
  `docs/product-intention.md` (sections 1–9 `[D]`, keeping sections 10 `[P]`
  and 11 `[O]` distinct) and added it to the "Start here" table.
- Audited and finished the uncommitted Spec 004 (`document-intake`)
  implementation that was on disk beyond the Dec 28 journal entry:
  - Fixed route model-binding parameter names in `src/routes/web.rs`
    (`{grant}` → `{matter_grant}`, `{page}` → `{document_page}`,
    `{unit}` → `{text_unit}`), which previously caused 500s on grant removal,
    page file/retry, and unit correction.
  - Added encrypted and 0-page PDF rejection in `src/http/handlers/documents.rs`.
  - Keyed cached split-page PDFs by `file.id` (avoiding cross-document
    collisions within a matter) and added a UUID to the `qpdf` temp directory.
  - Ordered `OcrRun` selection by `created_at` descending (not random UUID
    `max()`), deduplicated search hits to each page's latest run, and added
    `processing` to `unsearchable_pages` coverage counts.
  - Added permanent excerpt query support (`?page=&unit=&run=`) to
    `documents::show` so old run links remain immutable (C14) and search results
    open the target page and paragraph highlighted (C12).
  - Guarded `matters::store_grant` against duplicate grants and exposed
    `available_people` so `matters/Show.tsx` renders a same-org selector.
  - Replaced `window.prompt` in `matters/Document.tsx` with an inline
    correction editor keeping the original text visible, added cross-page and
    permalink indicators, and updated stale copy in `Dashboard.tsx`.
  - Fixed the synthetic PDF generator in `tests/documents_intake.rs` (missing
    closing `>>` on page dict), kept the `local` storage fake alive for the
    test scope, fixed 3 test assertion signatures, resolved clippy lints, and
    added `duplicate_grants_page_files_search_dedup_and_permalinks_work`.
- Cleared a stale `postmaster.pid` (PID collision after reboot) and restarted
  Homebrew `postgresql@14`. Verified migrations (`No pending migrations found.`).
- Started the local app via `npm run dev` (server at `http://127.0.0.1:8000`,
  queue worker on `database:default`, Vite dev server at `http://localhost:5173`).

## Gates

- `cargo test`: 65 passed, 0 failed (55 baseline + 10 in `documents_intake`).
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `npm run types:check`: clean.
- `npm run build`: green.

## Still open (Ian's calls / future deploy)

- All work on `feat/document-intake` remains uncommitted (no merge/commit
  without Ian's go-ahead).
- **004-O01:** real case material to Datalab's cloud (synthetic only until decided).
- `docs/product-intention.md` section 10 (`[P]`) and section 11 (`[O]`).
- Staging deploy items: verify `qpdf` on `lax` and add a queue worker.
- Browser check at 390px and desktop before merging; PDF viewer uses `<iframe>`
  with server-split page PDFs (no `pdfjs-dist` dependency yet).
