# 004 - Matter and document intake - Archaeology

**Status:** DRAFT 2026-12-28. Follows the APPROVED `00-brief.md` direction and
the approved Spec 005 workspace mockup (RW-U03): 004's screens ship as panes in
the 005 shell, not as standalone pages. The page-based 004 mockup is superseded
for layout; its states and rules still apply.

## Findings

| Thing | Location | Verdict | Constraint / note |
|---|---|---|---|
| Matter model, documents, pages, grants | — | NEW | Nothing exists: `src/models/` holds user, organization, team, invitation, audit_event only. No `Matter`, no document store, no migration. 004 builds the whole domain. |
| Org capability map | `src/services/capabilities.rs` | REUSE | `org.matters.create` (`org_admin`, `attorney`) already exists, default-deny, `outside_counsel` holds nothing. C1's create rule lands here unchanged. |
| Policy pattern with 404 denial | `src/models/team.rs` (`TeamPolicy`) | REUSE | Same shape 004 needs: authorization returns 404, never 403. The matter policy follows it; matter access = role + org + grant (brief, [P] table). |
| Audit | `src/services/audit_logger.rs`, `tests/architecture.rs` | REUSE | Sole writer, hash-chained, architecture test enforces it. C11's events (`matter.*`, `document.*`, plus `.denied`) go through `AuditLogger` only. Note the brief's warning: the logger rejects payload keys containing `hash`, so the file SHA-256 is never audited under such a key. |
| Authenticated shell | `resources/js/layouts/Authenticated.tsx` | EXTEND | Rebuilt 2026-12-28 to the approved 005 contract: activity rail, sidebar, status bar on desktop; drawer, one pane, bottom tabs on phone. 004 panes mount inside it; no second shell. |
| Theme tokens | `resources/css/app.css`, `design/tokens.md` | REUSE | Ocean Deep verbatim, mapped to Tailwind utilities. All 004 panes render from tokens; the new architecture test `react_components_use_theme_tokens_not_raw_hex` fails the suite on a raw hex in `resources/js`. |
| Dashboard panes | `resources/js/pages/Dashboard.tsx` | EXTEND | Honest empty panes today (Ross not connected, no matters, nothing computed). 004 replaces the Matters pane's empty state with real matters and adds the document panes (005 build order: shell with 004 panes first). |
| File storage | `.env` `FILESYSTEM_DISK=local`, framework filesystem docs | REUSE (004-D01) | No storage code exists yet. Local disk for dev/tests; all access through the storage API and authorized handlers only (004-D02). MinIO is installed on this Mac but unused; S3 is a later config change. |
| Queue | jobs table migration 0002, `QUEUE_CONNECTION=database` | EXTEND | No `src/jobs/` exists and no worker runs on staging. One job per page (004-D04) is new code; adding a staging worker is part of 004's deploy. |
| OCR provider | `docs/document-strategy-*`, `dev-journal/domain-knowledge/datalab-ocr.md` | NEW behind interface (004-D03/D07) | Datalab `balanced` + `exact_transcription` + word boxes, plus a `lite` second read, tested on 3 synthetic pages only. Fixture provider returns known results including a deliberate failure, so tests send nothing out. 004-O01 (real material to Datalab's cloud) is still [O]: synthetic only until Ian decides. |
| Page splitting | `qpdf` 12.3.2 on this Mac (`/usr/local/bin/qpdf`) | VERIFYING | Present locally; **unchecked on the server (lax)**. Archaeology records it as a deploy requirement to verify before the build relies on it. |
| Page images in the browser | — | NEW, unverified | `pdfjs-dist` is not a dependency. The viewer (C9) needs page rendering plus paragraph highlight at 390px; the dependency and its 390px behavior must be proven in the plan, not assumed (brief pre-mortem). The approved 005 mockup shows the shape: original page beside extracted text, tap either side to locate the other. |
| Keyword search | Laravel Rust `search.md` (installed 0.2.0 docs) | CONFLICT with brief assumption | The brief read the search docs at index level only. In full: search is an **optional Cargo feature** (`search`) and this app does not enable it (`Cargo.toml` has `database-postgres`, `redis`, `sqs`). The default `database` engine needs no extra service. So C12 needs one line in `Cargo.toml` plus a searchable text-unit model — a small, recorded change, decided in the schema delta. `pgvector` stays [O]. |
| Cross-page paragraphs | Datalab test, 2026-12-27 | NEW (004-D10) | `merge_cross_page` did not join the test paragraph. A platform second pass joins split paragraphs (C15); confidence derives from words, never relied on alone (C16). |
| Workspace chat / Ross | — | CONFLICT (deferred) | No agent service client exists in the Rust app. 004's non-goals already exclude Ross; asking navigates nothing yet. This feature is the supply chain only (intention rule 10). |

## Documentation review

| Framework feature | Doc URL / source | What it says | Verified |
|---|---|---|---|
| Disks, private files, inline response, test fake | https://laravel.com/rust/docs/filesystem (brief, 2026-12-27) | As cited in the brief | Yes |
| Uploads, 16 MB default, `LimitUploads` | https://laravel.com/rust/docs/requests, /middleware | Raise the limit on the upload route only | Yes |
| Job tries, backoff, batches, `finally` | https://laravel.com/rust/docs/queues (brief) | One job per page as a batch, 3 tries | Yes |
| Policies with 404 denial | `TeamPolicy` in this repo | Reuse the shape | Yes |
| Database full-text search | Installed docs `search.md` (laravel-rust 0.2.0) | Optional `search` Cargo feature; `database` engine is the default and needs no service; searchable fields are marked on the model | Yes — and it changes the brief's assumption (see CONFLICT above) |
| Datalab OCR API | https://docs.datalab.to/api-reference/convert-document | Tested on 3 synthetic pages; raw responses kept | Yes |

Anything undocumented stays [O]. Two items carry forward as open: 004-O01
(Datalab cloud for real material) and the browser PDF renderer choice.

## Files to touch (planned, for `06-plan.md` to finalize)

| File / area | Action | Reason |
|---|---|---|
| `database/migrations/0008+` | create | Matters, matter grants, files, documents, pages, text units, OCR runs (per `02-schema-delta.md`) |
| `src/models/matter.rs` (+ documents) | create | Domain models, `MatterPolicy` (404 denial), factories |
| `src/services/` document store + OCR provider | create | Storage boundary (004-D01/D02), provider interface with `datalab` + `fixture` (004-D03) |
| `src/jobs/` | create | One job per page, batch, retry (004-D04) |
| `src/http/handlers/` matters/documents | create | Authorized handlers; every read/write and denial audited (C11) |
| `resources/js/pages/` workspace panes | create/extend | Matters, documents, viewer, search, people as panes in the 005 shell |
| `Cargo.toml` | edit (one feature) | Enable `search` for C12 (recorded in the schema delta) |
| `tests/` | create | One verdict test per claim C1-C16, including denial and leak-sentinel cases |

## Protected files

- `src/services/audit_logger.rs` and its architecture test — reused, never bypassed.
- `resources/css/app.css` token definitions — the one home for hex values.
- The old PHP app (`ianbrucey/vision-law`) and the live databases — reference only; migrations and seeds run against test databases only.
- `docs/product-intention.md` sections 10-11 — positions are ruled one at a time; nothing here assumes one.

## Baseline

- Merged `main` at 68624af (Spikes S1-S3): 54 tests, fmt, clippy, types, build
  green (dev journal, 2026-12-27). The 2026-12-28 shell/token change adds one
  architecture test and rebuilds the authenticated layout; its fresh gate run
  is recorded in the dev journal entry for this work.
- Known cosmetic debt carried in: `npm run check` formatting flags in 17 files
  (7 pre-merge). Not 004's to fix mid-feature.
- Operational guard: after any merge touching `database/migrations/`, run
  `cargo run -- migrate` before using the app locally (journal bug-fix note,
  2026-12-27).

## Next artifacts

`02-schema-delta.md` (including the file/document split, 004-D08, and the
`search` feature decision) → `03-contract.md` (every operation's authorization
rule and audit event, allow and deny) → `04-fixtures.json` (synthetic PDFs: the
3-page letter, the 20-page set with page 7 failing, the encrypted file, the
renamed non-PDF, the duplicate) → `05-ui.md` (pane mapping against the approved
005 mockup) → `06-plan.md`. No build tickets execute until that chain exists.
