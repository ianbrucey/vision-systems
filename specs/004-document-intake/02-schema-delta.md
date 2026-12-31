# 004 - Matter and document intake - Schema delta

**Status:** DRAFT 2026-12-28, for Ian's review with the contract.
**Brief:** `00-brief.md` (APPROVED 2026-12-28). **Archaeology:** `01-archaeology.md`.
Migrations are forward-only. UUID primary keys follow the teams/organizations
shape; `users.id` is a bigint foreign key, as in `team_user`.

## Tables

### `matters` (migration 0008)

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `org_id` | uuid FK → organizations | Tenant key; every query scopes by it |
| `title` | string | Required (C1 validation error names this field) |
| `description` | text, nullable | |
| `lifecycle_state` | string, default `INTAKE` | Blueprint lifecycle; only `INTAKE` is reachable in this feature. Transitions are later work |
| `classification` | string, default `confidential` | confidential / privileged / work-product; drives the banner |
| `created_by` | bigint FK → users | Creating grants the creator (brief) |
| `created_at` / `updated_at` | timestamps | |

Index: `(org_id, updated_at, id)` for the matters list.

### `matter_grants` (migration 0008)

| Column | Type | Notes |
|---|---|---|
| `matter_id` | uuid FK → matters, cascade on delete | |
| `user_id` | bigint FK → users, cascade on delete | |
| `granted_by` | bigint FK → users | Who granted; the grant itself is audited (C11) |
| `created_at` | timestamp, DB default | Framework `attach` pattern from `team_user` |

Surrogate `id` PK (the framework needs a single key), unique
`(matter_id, user_id)`, index `(user_id)`. Same-org membership of
the grantee cannot be a foreign key, so the contract enforces it and C3 tests it.

### `files` (migration 0009)

One row per uploaded file. A file is never altered (004-D06, addendum A-2).

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `org_id`, `matter_id` | uuid FKs | Tenant + matter keys on the row itself, so no query ever joins to scope |
| `original_name` | string | As uploaded |
| `stored_path` | string | Key on the `local` disk (004-D01); served only through authorized handlers (004-D02) |
| `sha256` | string (hex) | Of the stored bytes (C4). Never written to an audit payload under a key containing `hash` (logger blocklist) |
| `byte_size` | bigint | Limit 100 MB enforced at the route (C4) |
| `page_count` | integer, nullable | Filled after the split; an unreadable or encrypted PDF is rejected before a row survives (C4) |
| `uploaded_by` | bigint FK → users | The queue worker acts for this user |
| `created_at` / `updated_at` | timestamps | |

Unique `(matter_id, sha256)`: the second upload of the same bytes is refused
with the existing document named (C5). The same bytes in a different matter are
a different row — dedupe is per matter, as the brief states.

### `documents` (migration 0009)

A document is a page range in a file (004-D08). In this feature each upload
creates exactly one document covering the whole file; the split is in the model
now so splitting screens later need no migration.

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `org_id`, `matter_id`, `file_id` | uuid FKs | |
| `title` | string | Defaults to the file name without extension |
| `page_start`, `page_end` | integer | 1-based, within the file; original file page numbers are always kept |
| `kind` | string, nullable | Cheap type label when known; typed overlays only where a computation needs them (intention P-9) |
| `classification` | string, default `confidential` | Inherits the matter's until set |
| `created_at` / `updated_at` | timestamps | |

Index: `(matter_id, created_at, id)`.

### `document_pages` (migration 0010)

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `document_id`, `file_id` | uuid FKs | |
| `org_id`, `matter_id` | uuid FKs | Denormalized tenant keys (same rule as `files`) |
| `page_number` | integer | The original file's page number (A-2) |
| `status` | string, default `pending` | `pending` / `processing` / `read` / `failed` / `blank` / `reviewed` (addendum A-1). Every page has one at all times (C13) |
| `failure_reason` | text, nullable | Shown with the Failed state; retry touches only this page (C7) |
| `created_at` / `updated_at` | timestamps | |

Unique `(document_id, page_number)`; index `(document_id, status)`.

### `ocr_runs` (migration 0010)

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | Part of every excerpt address (A-5) |
| `document_page_id` | uuid FK | |
| `provider` | string | `datalab` or `fixture` (004-D03) |
| `mode` | string | e.g. `balanced`, `lite` (004-D07) |
| `raw_response` | jsonb, nullable | The provider's raw response, kept for every run (A-5). Fixture runs store their payload |
| `created_at` | timestamp | A re-read is a new run; old runs and their units are never rewritten (C14) |

### `text_units` (migration 0010)

Paragraph or item level (004-D05). No sentence or fact extraction.

| Column | Type | Notes |
|---|---|---|
| `id` | uuid PK | |
| `document_page_id`, `ocr_run_id` | uuid FKs | Provenance (C8) |
| `org_id`, `matter_id`, `document_id` | uuid FKs | Denormalized for scoped search (C12) |
| `sequence` | integer | Reading order on the page |
| `kind` | string | `paragraph` / `item` / `heading` |
| `text` | text | The OCR text. Never mutated after insert (supersede, never rewrite) |
| `corrected_text` | text, nullable | Stored beside the original (C10); both stay visible; search reads the corrected word too (C12) |
| `bbox` | jsonb | Position box on the page (normalized coordinates); drives the side-by-side highlight (C9) |
| `confidence` | double, nullable | Derived from word confidences; never relied on alone (C16) |
| `needs_check` | boolean, default false | Set when the second read disagrees on a critical value (C16, A-3) |
| `cross_page_group` | uuid, nullable | The joining pass (004-D10) stamps one group id on the two page-units that form a single paragraph, each keeping its own box (C15) |
| `created_at` / `updated_at` | timestamps | |

Indexes: `(document_page_id, sequence)`; `(matter_id)`. Keyword search (C12) runs as a case-insensitive contains query over `text`
and `corrected_text`, scoped by `matter_id` on the row: Postgres keyword
search with no new service and no optional Cargo feature. (The archaeology
found the framework's `search` feature is optional and not enabled; this
delta originally proposed enabling it. The contains query was chosen instead
— same store, same scoping — and is recorded here so the plan and the code
agree.)

## Decisions carried in this delta

- **Denormalized tenant keys.** Every document-domain table carries `org_id`
  (and the page/unit tables carry `matter_id` and `document_id`) so scoping is
  a column filter on the row, never a join that can be forgotten. This is the
  "cross-tenant access impossible by construction" rule made physical.
- **No deletion paths.** Nothing in this feature deletes a matter, file,
  document, page, or unit. Retention, holds, and disposition are later features
  with their own authorization and audit; these tables are shaped so a hold can
  scope by matter when that work lands.
- **No content in audit payloads.** Document text, narrative text, file bytes,
  and the OCR key never enter audit payloads or logs (brief leak sentinels);
  audit rows name ids, counts, and outcomes only.
- **Corrections are data, not edits.** `corrected_text` beside `text`, both
  audited (C10/C11), matches supersede-never-rewrite (intention rule 9).

## Migration order

1. `0008` — `matters`, `matter_grants`.
2. `0009` — `files`, `documents`.
3. `0010` — `document_pages`, `ocr_runs`, `text_units`.

Each migration is its own file and accepts `&mut AnyTransaction`. After any
merge that lands them, run `cargo run -- migrate` before using the app locally
(the Dec 27 journal guard).

## Out of this delta

Chunked upload state, document versions, split/merge screens, classification
beyond the label, legal holds, embeddings or any vector store (`pgvector`
stays [O]), and the agent memory store (014-D03, still open).
