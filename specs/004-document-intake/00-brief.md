# 004 - Matter and document intake - Brief

**Status:** APPROVED by Ian, 2026-12-28. Claims C1-C16, the proposed decisions
004-D01 to 004-D10, and the role table are approved as written. 004-O01 (real
material to Datalab's cloud) remains [O]: synthetic documents only until Ian
decides it separately.

## Goal

A user creates a matter, uploads a PDF to it, and reads the extracted text beside
the original page, with every paragraph traceable to its page and position.

This is the first piece of the supply chain (intention rule 10) and the start of
process stage 1, Intake.

## Claims

| ID | Capability | Verdict (binary test) | Anchor |
|---|---|---|---|
| C1 | Create and list matters | An `org_admin` or `attorney` creates a matter and sees it listed; `paralegal` and `viewer` get 404 on create | Blueprint 4; `org.matters.create` |
| C2 | Matter access | A user with no grant, and a user from another org, get 404 on the matter, its documents, and every page file; each denial is audited | AGENTS non-negotiables |
| C3 | Add and remove people | A creator or `org_admin` grants a same-org user access; removing the grant cuts access on the next request | Blueprint 4 |
| C4 | Upload a PDF | A PDF up to 100 MB and 500 pages is stored unchanged with its SHA-256; other types, encrypted or unreadable PDFs, and oversize files are rejected with a reason | Blueprint 3.1 |
| C5 | Duplicate upload | The same bytes uploaded twice to one matter create no second document and say which one exists | Strategy brief, processing |
| C6 | Page-by-page OCR in the queue | A 20-page fixture yields 20 page records, each with text units; rerunning the job changes nothing | Strategy brief, processing |
| C7 | A bad page is flagged, not lost | With page 7 failing, 19 pages complete, page 7 shows Failed with a reason, and Retry processes only page 7 | Spike S4 pass bar |
| C8 | Paragraph provenance | Every text unit has a page number, position box, confidence, and OCR run id | Intention P-9 |
| C9 | Side-by-side view | Selecting a paragraph highlights its box on the page image of the original; works at 390px | Strategy brief, review |
| C10 | Correct the text | A correction is stored beside the OCR text, the original stays visible, and both actions are audited | Parsing brief |
| C11 | Audit | Upload, view, download, correct, retry, grant, search, and every denial write one audit event through `AuditLogger` | AGENTS non-negotiables |
| C12 | Keyword search | A phrase on a known page of a fixture is returned and opens that paragraph highlighted; a corrected word is found; a user without access to a matter gets none of its results | Addendum A-5; blueprint 3.1 |
| C13 | Page coverage | Every page has a status, and search results say how many pages of the matter could not be searched | Addendum A-1 |
| C14 | Permanent excerpt address | After a page is read again, a link made before the re-read still shows the same words | Addendum A-5 |
| C15 | Paragraph across pages | A fixture paragraph split over two pages becomes one unit with a box on each | Addendum A-5 |
| C16 | Second read | An amount that differs between the two reads of a text-layer fixture is flagged "Check this text" | Addendum A-3 |

## Who can do what [P]

Access = role + organization + a grant on the matter.

| Role | Create matter | Read (with grant) | Upload, correct, retry (with grant) | Manage people |
|---|---|---|---|---|
| `org_admin` | Yes | All matters in own org, no grant needed | Yes | Yes |
| `attorney` | Yes | Yes | Yes | On matters they created |
| `paralegal` | No | Yes | Yes | No |
| `viewer` | No | Yes | No | No |
| `outside_counsel` | No | Yes | No | No |

Creating a matter grants the creator. Team grants are deferred.

## Decisions proposed in this brief [P]

| ID | Proposal | Why |
|---|---|---|
| 004-D01 | **Storage:** the `local` disk (`storage/app/private/`) for development and tests. All file access goes through the storage API, so S3-compatible storage is a later configuration change | Works today with no new service. MinIO is already installed here for when we test S3 |
| 004-D02 | **Files are served only through authorized handlers.** No public disk, no shareable URLs | Server-side authorization on every read |
| 004-D03 | **OCR sits behind a provider interface** with two providers: `datalab` and a `fixture` provider that returns known results, including a deliberate failure | Tests and local work need no key and send nothing out |
| 004-D04 | **One job per page**, dispatched as a batch, 3 tries with backoff | 1,000 pages is 1,000 small resumable jobs |
| 004-D05 | **Text units are paragraph or item level**, with a section heading label where the OCR gives one. No sentence or fact extraction | Intention P-9; facts are process stage 8 |
| 004-D06 | **A document is immutable.** A new file is a new document; version chains come later | Supersede, never rewrite |
| 004-D07 | **Datalab `balanced` with `exact_transcription` and word boxes**, plus a `lite` pass where the PDF has its own text. Raw responses are kept | OCR test of 2026-12-27 |
| 004-D08 | **A file and a document are separate records.** A document is a page range in a file; in this feature each upload is one document | Addendum A-2: in the schema now, splitting screens later |
| 004-D09 | **Keyword search uses the framework's database search** on Postgres | No new service; `pgvector` stays open |
| 004-D10 | **A second pass joins paragraphs across pages** after all pages are read | Datalab's merge option did not join the test paragraph |

## Open - needs your answer [O]

| ID | Question | What it blocks |
|---|---|---|
| 004-O01 | May documents be sent to Datalab's cloud, and for which material? | Running real OCR. Until answered, only synthetic documents go to Datalab |

A Datalab API key is in the local `.env` (added 2026-12-27).

## Security and audit

- **Actors:** the five roles above, plus the queue worker acting for the uploader.
- **Data classes:** confidential, privileged, work product.
- **Allow events:** `matter.created`, `matter.viewed`, `matter.grant.added`, `matter.grant.removed`, `document.uploaded`, `document.viewed`, `document.downloaded`, `document.text.corrected`, `document.page.retried`, `document.processed`.
- **Denial events:** each operation's name with `.denied`.
- **Leak sentinels:** document text, narrative text, file contents, and the OCR API key never appear in logs or audit payloads. Note: `AuditLogger` rejects payload keys containing `hash`, so the file digest is not audited under such a key.
- **Banner:** matter screens carry the confidentiality banner.

## Evidence

Synthetic PDFs only (014-D07): a 3-page letter, a 20-page set with one page set
to fail, an encrypted PDF, a non-PDF renamed `.pdf`, and a duplicate.

## Pre-mortem

| Risk | Response |
|---|---|
| Splitting pages needs a tool. `qpdf` is on this Mac; the server is unchecked | Verify in archaeology; record it as a deploy requirement |
| Showing page images with highlights needs a PDF renderer in the browser (likely `pdfjs-dist`, a new dependency) | Verify at 390px before committing to it |
| Large uploads: the default limit is 16 MB | Raise it on the upload route only; chunked upload is a later feature |
| Datalab gives a box per block, but confidence only per word, and it was flat in testing | Derive unit confidence from words; do not rely on it alone (C16) |
| Staging runs no queue worker | Adding one is part of this feature's deploy |
| No malware scanning yet, though the blueprint requires it | Recorded gap: synthetic files only until scanning exists |

## Non-goals

Chunked or resumable upload; Office, image, or email files; S3 configuration;
meaning-based search and embeddings; splitting screens; a second OCR engine for
scans; document classification and evidence tagging; page
reorder or delete; narrative capture; Ross; claims, facts, or any Battle-Sim
record; deadlines, sharing, retention.

## Documentation review (Laravel Rust, checked 2026-12-27; project on 0.2)

| Feature | Documentation | Verified |
|---|---|---|
| Disks, private files, inline response, test fake | https://laravel.com/rust/docs/filesystem | Yes |
| Uploads, 16 MB default, `LimitUploads` | https://laravel.com/rust/docs/requests and /middleware | Yes |
| Job `tries`, `backoff`, `timeout` | https://laravel.com/rust/docs/queues/sections/5-retries-and-timeouts.md | Yes |
| Job batches and `finally` callback | https://laravel.com/rust/docs/queues/sections/9-job-batches.md | Yes |
| Policies with 404 denial | Already in use (`TeamPolicy`) | Yes |
| Datalab OCR API | https://docs.datalab.to/api-reference/convert-document | Yes, and tested on 3 synthetic pages |
| Database full-text search | https://laravel.com/rust/docs/search | Index level only; read in full at archaeology |

## Approval

| Role | Name | Date | Result |
|---|---|---|---|
| Product owner | Ian | 2026-12-28 | Approved as written |
| Product owner | Ian | | |
