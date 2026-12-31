# 004 - Matter and document intake - Contract

**Status:** DRAFT 2026-12-28, with `02-schema-delta.md` for Ian's review.
Every operation names its authorization rule and its audit event. Denied
operations return 404 and are audited; nothing restricted leaks in props,
errors, logs, or queue payloads.

## Authorization in one place

Access = role capability + organization + matter grant (brief role table).
`MatterPolicy` is the only door: handlers authorize through it before any
data access, following `TeamPolicy`'s 404 shape. `org_admin` reads all
matters in their own org. A grant cut takes effect on the next request (C3).

| Operation | Who (with grant unless noted) | Audit allow | Audit deny |
|---|---|---|---|
| List matters | any org member (only granted/org matters shown) | — (list is not a sensitive read of one matter) | — |
| Create matter | `org_admin`, `attorney` | `matter.created` | `matter.create.denied` |
| View matter | grant holder; `org_admin` in-org | `matter.viewed` | `matter.view.denied` |
| Add/remove person | creator or `org_admin`, same-org grantee only | `matter.grant.added` / `matter.grant.removed` | `matter.grant.denied` |
| Upload document | `org_admin`, `attorney`, `paralegal` | `document.uploaded` | `document.upload.denied` |
| View/download file or page | grant holder (read) | `document.viewed` / `document.downloaded` | `document.view.denied` / `document.download.denied` |
| Correct text, retry page | `org_admin`, `attorney`, `paralegal` | `document.text.corrected` / `document.page.retried` | `.denied` variants |
| Search matter | grant holder (read) | `document.searched` | `document.search.denied` |

## Routes and props (Inertia, inside the 005 shell)

- `GET /matters` → `matters/Index` pane: matters the user can access, each with
  document counts and attention flags. `POST /matters` creates and grants the
  creator, then redirects to the matter. Invalid: blank title names the field.
- `GET /matters/{matter}` → `matters/Show`: documents with per-file page
  status rollups (read/failed/processing), coverage line (pages read of
  total, pages not searchable), people, confidentiality banner.
- `POST /matters/{matter}/documents` (upload, PDF only, ≤100 MB, ≤500 pages):
  stores unchanged bytes, computes SHA-256, dedupes per matter (C5: the
  response names the existing document), splits pages, creates page rows, and
  dispatches one job per page as a batch. Non-PDF, encrypted, or unreadable
  files are rejected with the reason and no surviving file row (C4).
- `GET /matters/{matter}/documents/{document}` → viewer pane: page images
  served only from `GET /matters/{matter}/documents/{document}/pages/{n}/image`
  (authorized handler, no public URL, 004-D02), text units with boxes,
  corrections beside originals (C9, C10).
- `POST .../pages/{n}/retry` reprocesses only that page (C7).
  `POST .../units/{unit}/correction` stores `corrected_text` (C10).
- `GET /matters/{matter}/search?q=` → results open the paragraph highlighted;
  the response states how many pages could not be searched (C12, C13).
  Excerpt links address file + OCR run + unit + range, so a re-read never
  moves an old citation (C14).

## Processing

`ProcessDocumentPage` job (one per page, batch, 3 tries with backoff, 004-D04):
splits the page image with the system `qpdf`-verified pipeline, calls the OCR
provider interface — `fixture` in tests and local work, `datalab` only where
004-O01 allows — stores the raw response on a new `ocr_runs` row, writes text
units with boxes and derived confidence, runs the second `lite` read where a
text layer exists and flags disagreements `needs_check` (C16), and marks the
page `read` / `blank` / `failed` with a reason. Re-running a completed page job
changes nothing (idempotent on run + page). A final pass joins paragraphs split
across pages into one `cross_page_group` (C15, 004-D10).

## Errors and leak rules

Validation names the field. Authorization is 404 with a `.denied` audit event.
Restricted strings (document text, file contents, the OCR key) never appear in
Inertia props beyond the authorized viewer/search payloads themselves, in
error messages, in logs, or in audit payloads — audit rows carry ids, counts,
page numbers, and outcomes only. The worker acts as the uploader; its audit
events name that actor.
