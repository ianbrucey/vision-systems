# Vision Systems - Product Blueprint

**Status:** [D] Decided 2026-12-03 - ported from the old PHP app's product
blueprint (DRAFT, 2026-10-06) and rewritten for the platform. The old
blueprint defined Vision Law, the legal application built for the Georgia
DOT RFI. This blueprint defines Vision Systems, the platform, with Vision
Law as its first vertical pack. The RFI closed Oct 28, 2026; RFI-specific
posture and matrices stay in the old repo as archive and are not carried
over.

Decisions below are tagged:

- **[D] Decided** - agents may build against it.
- **[P] Proposed** - available for review, not implementation authority.
- **[O] Open** - work that depends on it stops or explicitly defers it.

---

## 1. What Vision Systems is

Vision Systems is a generic AI document platform [D]. One engine:

- ingestion and OCR (Datalab default; Mistral OCR 4.1 to be tested on the
  same real pages, see the roadmap Phase 5);
- a page-anchored document store;
- a corpus the platform answers from;
- a grounded agent that retrieves and cites instead of recalling;
- document generation;
- a human review checkpoint;
- an audit trail over everything.

Nothing legal-specific lives in the engine [D]. Vision Law is the first
vertical pack; the platform is white-labelable per client (013-D01). The
agent is Ross.

The platform is the rebuild of Justice Quest's earlier legal-tech work. The
old PHP app (`ianbrucey/vision-law`) is the reference implementation only:
its document-ingestion, OCR, and semantic-search designs inform the new
build, but no old code is carried over as architecture [D]. The Python
ADK agent service **may** survive as a worker service behind the
AgentRunner seam; that is a per-phase decision, not a platform commitment
[P]. Default is keep.

### 1.1 Response posture (carried from the old blueprint)

Claim "yes" only where the acceptance criteria are met **and demoable**.
Everything else is an honest "partially" with a dated delivery path.
Never claim a capability that is a mock, and never present roadmap items
as delivered functionality [D].

## 2. Who it is for

| Persona | What they do in Vision Systems |
|---|---|
| **Attorney** | Owns matters, reviews and approves drafts, assigns work, manages deadlines and outside counsel, runs disposition review. |
| **Paralegal / legal staff** | Uploads and organizes documents, runs searches, manages tasks and calendar events, prepares drafts for review, applies matter templates. |
| **Org administrator** | Manages users, teams, roles, retention policies, audit exports, SSO/MFA policy, integrations. |
| **Outside counsel** | Matter-scoped external collaborator: sees only invited matters (optionally folder-scoped), cannot enumerate org users or access admin screens; every action is audit-marked `external`. |

Onboarding is **invitation-based** [D] - there is no open self-registration
into a customer org. (Public self-registration exists only for trial/demo
orgs, if offered at all [P].)

## 3. Core workflows

Four workflows, in the order a matter actually lives them. The thin
vertical slice that proves the system is **matter → document → deadline →
share** [D].

### 3.1 Matter → Document

An attorney creates a matter (optionally from a template: pre-filled
checklists, requested documents, tasks with computed due dates). Documents
attach to the matter: uploaded files (single-shot or chunked/resumable),
authored documents written in the built-in editor, or documents generated
from templates with merge fields. Every document is scanned, validated,
text-extracted or OCR'd, versioned immutably, and full-text searchable -
but only ever within the matters the user is authorized to see.

### 3.2 Document → Deadline

Trigger events on a matter (complaint filed, discovery served, custom
dates) feed a **data-driven deadline rules engine**: jurisdiction × matter
type × trigger → computed deadlines with business-day math against a
court-holiday calendar. Rules live in data tables with mandatory legal
citations and a `verified` flag; **unverified rules never compute
deadlines** [D]. Date changes recalculate dependents transactionally and
notify affected users. Reminders fire via a durable notification pipeline
with escalation when a deadline passes with its task still open.

### 3.3 Deadline → Share

Matters and documents move outward under control: internal share links for
authenticated org users, external expiring links for clients/experts/courts
(with upload-back, password, view-limit options), matter-scoped
outside-counsel invitations, and encrypted signed-manifest transfer
packages for productions. Every share is expirable, revocable, and
audit-logged.

### 3.4 Drafting (the intelligence layer)

Agentic drafting assistance operates in **controlled working copies** (see
`drafting-architecture.md`): template → structured draft → agent fills
sections using matter-document retrieval with citations → HTML preview →
section-level human edit or agent revise → approve exact version → commit
with `filed`/`sent` tags. AI is a differentiator, never a dependency: the
deterministic core (CRUD, calendaring, matter management) works fully
without it [D].

## 4. The matter as central object

**The matter is the root container and the authorization boundary for all
legal work** [D]. Documents, calendar events, tasks, deadlines, comments,
message threads, parties, shares, drafts, retention holds, and audit events
all belong to exactly one matter. There is no second ownership model:
features must not invent competing containers.

- A matter has exactly one lifecycle state at a time: `INTAKE → ACTIVE →
  DISCOVERY → PRE_TRIAL → TRIAL_SETTLEMENT → CLOSED → RETENTION_HOLD →
  DISPOSITION`, with only defined transitions allowed.
- Permissions resolve at the matter level: org role + team grants + direct
  matter grants, with `outside_counsel` default-deny except by explicit
  grant.
- Authorization failures never leak existence: cross-boundary access
  returns 404-not-403 semantics [D].
- "Cases" and "matters" are the same thing; the product standardizes on
  **matter**.

The accepted matter schema (spec 006, frozen 2026-10-07 in the old app:
`matters`, `matter_parties`, `matter_comments`, `matter_comment_reads`,
`matter_links`, `matter_document_log`, `matter_grants`, activity feed as a
read model over `audit_events`) is archived intent for the rewrite, not a
current schema. Phase 3 re-decides the schema against this blueprint; the
old schema delta lives in the old repo at
`specs/006-matter-model/02-schema-delta.md`.

## 5. Architecture decisions

### 5.1 Platform [D]

- **Greenfield Laravel Rust** application (this repo), API-first; the web UI
  consumes the same API agents and integrations use.
- **Multi-tenant from day one:** org → teams → matters scoping on every
  query; tenant keys on every tenant-owned table; cross-tenant access
  impossible by construction.
- **PostgreSQL**; CI and tests run against PostgreSQL, never SQLite.
- **Drafting intelligence via the ADK agent service behind the AgentRunner
  seam** [D]; the Python OCR/chunking pipeline may remain a worker service
  behind platform-owned interfaces [P].
- **No framework or AI SDK decision substitutes for drafting mechanics** -
  see `drafting-architecture.md`, which must be approved before drafting
  work is distributed.

### 5.2 Data-driven rules [D]

Court deadlines, retention schedules, matter templates, and the RBAC
permission matrix live in **data tables / configuration files, not code**.
Rule accuracy for court deadlines is verified against primary sources
(statutes, court rules) before any rule ships; every rule carries its
citation.

### 5.3 AI governance [D]

- Model providers are called only through an **AI gateway**; privileged
  tools require recorded human approval.
- Every AI-generated answer or draft section is **permission-scoped** and
  carries **citations to source documents**; fixed synthetic matters
  evaluate tool choice, provenance, and abstention - never exact prose.
- AI output never substitutes for deterministic authorization, deadline
  math, retention logic, or audit.
- The same core workflow remains usable without AI.
- **Traceability (the design law):** every answer is grounded in retrieved
  material with its source; gaps are noted, never papered over;
  confidence is stated in plain-language bands; numbers are never invented.

## 6. Non-negotiables

These hold regardless of phase or schedule pressure.

1. **[D] Server-side matter-level authorization.** Every matter-scoped
   endpoint calls one centralized authorization check before any data
   access. No client-side filtering as a security boundary. 404-not-403
   semantics on denial.
2. **[D] Append-only audit.** Every mutation - and every sensitive read -
   writes an immutable audit record (hash-chained, DB-enforced insert-only).
   If it isn't logged, it didn't happen. Audit includes actor, action,
   object identity, before/after, IP, and timestamp.
3. **[D] Git working-copy drafting.** Drafts are developed on branches;
   **merge = approval**; history = audit trail. Filed and released drafts
   are tagged (`filed`, `sent`); approved versions are immutable.
4. **[D] Retention and legal holds that actually hold.** A legal hold blocks
   hard delete, version purge, matter archival, and disposition (HTTP 423 /
   409). Holds survive reassignment and user deactivation. Destruction
   requires dual control (two distinct approvers) and leaves a permanent
   tombstone.
5. **[D] Thin-real integrations first.** Ship working narrow integrations
   (OAuth + file pull/push + export) before deep ones. Never demo vapor;
   never claim an integration that is a mock.
6. **[D] Deterministic legal math.** Deadline computation is pure,
   deterministic, and unit-tested; no AI in the deadline path. Unverified
   rules are excluded from computation.
7. **[P] Rendering fidelity without content mutation.** The renderer converts
   the canonical draft to HTML/PDF/DOCX; rendering must never alter content.

## 7. Decision register (claims index)

| # | Claim | Tag |
|---|---|---|
| D-01 | Greenfield Laravel Rust; the platform owns HTTP/auth/jobs/UI/agent orchestration | [D] |
| D-02 | Matter is the single central object and authorization boundary | [D] |
| D-03 | Multi-tenant org → teams → matters; cross-tenant access impossible by construction | [D] |
| D-04 | Server-side matter-level authorization; 404-not-403 semantics | [D] |
| D-05 | Append-only, hash-chained audit; DB-enforced insert-only | [D] |
| D-06 | Git working-copy drafting: branch = draft, merge = approval, history = audit | [D] |
| D-07 | Legal holds block deletion/disposition; dual-control destruction with tombstone | [D] |
| D-08 | Deadline rules are data with mandatory citations; unverified rules never compute | [D] |
| D-09 | Drafting intelligence via the ADK agent service behind the AgentRunner seam (no Claude) | [D] |
| D-10 | Thin-vertical-slice delivery: matter → upload → deadline → share demonstrable early | [D] |
| D-11 | Invitation-based onboarding for customer orgs | [D] |
| D-12 | Thin-real integrations before deep ones; no vapor demos | [D] |
| D-13 | Traceability is the design law: grounded answers, gaps noted, plain-language confidence, never invented numbers | [D] |
| P-01 | Python OCR/chunking pipeline may survive as a worker service behind platform interfaces | [P] |
| P-02 | Rendering pipeline: structured draft → HTML → PDF via headless Chromium; DOCX export with styles | [P] |
| P-03 | Public self-registration limited to trial/demo orgs, if offered | [P] |
| O-01 | **Exact draft document serialization format** (structured DB sections vs. document file in repo vs. hybrid with authority rule) | [O] |
| O-02 | **Merge / coauthoring UX** (how concurrent human edits reconcile; what the review surface looks like) | [O] |
| O-03 | **AI provider choice** (which model provider(s) back the AI gateway; cost/latency/data-boundary tradeoffs) | [O] |

Work that depends on an [O] item stops or explicitly defers it. [P] items
are reviewable but not implementation authority.

## 8. Open questions for the product owner

1. Which jurisdictions' deadline rules ship first? (Proposed: Georgia state civil + federal civil.)
2. Who verifies deadline rules against primary sources, and by when?
3. Pricing/TCO model: per-user SaaS tiers? Per-matter? Implementation package?
4. Retention schedules: encode a Georgia/agency records schedule, or ship configurable defaults?
5. Matter numbering scheme: `YYYY-NNNN` per org, or customer-defined?
6. Outside counsel authentication: email-invite + password, or federated IdP (SAML)?
7. Storage backend: S3-compatible (which region/residency?) vs. self-hosted?
8. OCR provider: cloud API (data-boundary acceptable?) vs. self-hosted? (Datalab is the default; Mistral OCR 4.1 to be tested.)
9. E-signature: in scope for a later phase, or out entirely?
10. Client portal: is the external share-link model sufficient, or is a full client portal expected?

## 9. Source map

- Build order and timeline: the rewrite roadmap (outside this repo; see `README.md`)
- Drafting mechanics: `docs/drafting-architecture.md`
- Build discipline: `docs/planning-protocol.md`, `docs/build-protocol.md`
- Decisions and open questions: `docs/decisions.md`
- Per-feature work: `specs/<NNN>-<slug>/` (see `specs/_template/`)

---

## Source record

Ported Dec 3, 2026 from the old PHP app's `docs/PRODUCT_BLUEPRINT.md`
(DRAFT, 2026-10-06, `/opt/vl-spec013`). The product was redefined from
Vision Law (the legal application) to Vision Systems (the platform, Vision
Law first pack) per 013-D01. RFI-specific posture, the RFI requirements
matrix, and the Oct 28, 2026 timeline were not carried over.
