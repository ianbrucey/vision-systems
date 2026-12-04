# Vision Systems build protocol

**Status:** [D] Decided 2026-12-03 - ported from the old PHP app's build
protocol (decided 2026-10-06) and adapted to Laravel Rust. The order of
work, the gates, and the decision discipline are unchanged; only the tools
and the component model changed.
**Purpose:** Agent-first build discipline for Vision Systems: requirements
become approved, testable, conflict-resistant work.

## Decision summary

This protocol defines how requirements become approved, testable,
conflict-resistant work in Vision Systems.

Vision Systems adopts this sequence:

> system decisions → approved feature brief → repository archaeology →
> schema/contract/fixtures/UI artifacts → atomic tickets → isolated
> execution → independent review → green CI → dev deployment → freeze
> and record lessons

The most important rule is: **agents do not begin from a conversation or a
feature name. They begin from an approved contract with binary verdicts.**

This document is a proposed protocol, not approval to start every feature.
The drafting source of truth, repository model, tenancy boundary, and AI
execution model remain architecture decisions that must be settled before
drafting work is distributed.

---

## 1. Protocol foundations

### Adopt unchanged

- **No brief, no work.** Every meaningful feature starts with an approved
  strategic brief.
- **Brief, then mockup, then Ian's approval, then code.** In that order.
  The Spec 015 rejection taught us this order; it is not optional.
- **Claims have binary verdicts.** Each capability is paired with a named
  test or other yes/no proof.
- **Archaeology before design.** Agents classify existing code as REUSE,
  EXTEND, NEW, or CONFLICT before proposing implementation.
- **Contracts before code.** Routes, service interfaces, data fields,
  authorization requirements, error behavior, events, and outputs are
  settled before tickets.
- **Documentation review before design.** For every framework feature a
  brief touches, check the version-matched Laravel Rust docs (and the
  OpenUI docs for generative UI) and record the doc URL and version.
  Build to what the docs say. Anything the docs do not cover is an [O]
  item, never a guess. Laravel Rust is in beta and its APIs may change;
  memory and habit from Laravel PHP are not a source.
- **Fixtures before logic.** Test scenarios exist before implementation so
  agents build against the same facts.
- **Backend-out tickets.** Schema and domain seams precede transport, UI,
  and integration work.
- **Tests ship with each ticket.** A feature is not complete because it
  runs; it is complete when its verdicts are green.
- **Architecture laws are executable.** Critical boundaries are enforced by
  tests, not prose alone.
- **One home per fact.** Decisions, schema, contracts, and lessons each have
  a canonical location.
- **Complex bug fixes require a guard.** Every significant fix ends with a
  regression test, architecture test, or recorded rule.
- **Parallel work requires disjoint ownership.** Shared files and
  integration points belong to an orchestrator.

### Adapt for the legal domain

Authorization and data governance use legal-specific controls:

- organization and tenant boundaries;
- matter membership and ethical walls;
- internal, confidential, privileged, work-product, and externally shared
  data classes;
- role and matter relationship;
- document version, legal hold, retention, and disposition state;
- drafting approval and release state;
- court-rule provenance and effective dates;
- AI tool permissions and human-approval requirements.

### Do not copy

- entities, roles, fixtures, UI branding, or roadmaps from other projects;
- assumptions that self-registration is allowed;
- a package or pattern merely because another project uses it;
- any feature-specific decision without confirming it against the product
  blueprint and architecture decisions;
- any PHP-era pattern that has no Rust equivalent without recording it as an
  open question first (see §2).

---

## 2. PHP to Rust translation map

Where the old protocol named a PHP tool or pattern, the rewrite uses the
Rust equivalent. Where there is no equivalent yet, the item is marked [O]
and Phase 0 decides it; do not guess.

| Old (PHP app) | New (Laravel Rust) | Note |
| --- | --- | --- |
| Laravel 13 / PHP 8.4 | Laravel Rust (beta, Dec 1, 2026) | Axum + Tokio, single binary. Near feature parity; gaps are Phase 0's job to name. |
| Blade components `<x-ui.*>`, `<x-vs.*>` | React + TypeScript components under Inertia | See `docs/ui-standards.md`. No Blade exists in Laravel Rust. The component inventory carries over; the mapping of each old component to a React component is decided per feature, not invented here. |
| Livewire (stateful surfaces) | Inertia + React state, server-driven where the old app used Livewire | [O] Open: whether any surface needs a Livewire-style persistent connection, and what replaces it. Do not assume. |
| Pest / PHPUnit | `cargo test` (Rust's built-in test framework) | [O] Open: whether an additional harness is adopted; Phase 0 decides and records it. |
| Pint (`preset: laravel`) | `cargo fmt` | Formatting gate, same role. |
| PHPStan level 7 (+ Larastan) | `cargo clippy` | Static-analysis gate, same role. Clippy lints are not a line-for-line match for PHPStan level 7; the gate is "clippy clean on the project's lint set", defined in `docs/testing.md`. |
| Vite + Tailwind v4 `@theme` | Vite (or the Laravel Rust default asset pipeline) + Tailwind | [O] Open: confirm the asset pipeline Laravel Rust ships and how Tailwind tokens are wired. Phase 0. |
| `php artisan test` | `cargo test` (plus frontend tests, see `docs/testing.md`) | |
| `php artisan migrate` | Laravel Rust migrations | Forward-only in the beta. No rollback step exists; a bad migration is fixed by a new forward migration. |
| PostgreSQL + pgvector | PostgreSQL | pgvector use in the rewrite is [O] until Phase 0 confirms the vector story (extension availability, client crate). |
| Python ADK agent service | Kept as-is behind the AgentRunner seam | Default is keep; a port to Rust needs its own justification (Phase 0). |
| `tests/Architecture/*` (Pest) | Rust tests that enforce architecture doors | Same role: tests that read source and assert boundaries (for example, no raw hex in components). See `docs/testing.md`. |

---

## 3. Two planning layers

### System layer: standing law

The repository holds a small set of authoritative documents under `docs/`:

```text
docs/
  product-blueprint.md
  decisions.md
  build-protocol.md
  planning-protocol.md
  style-guide.md
  ui-standards.md
  testing.md
  drafting-architecture.md
```

Each decision is tagged:

- **[D] Decided** - agents may build against it.
- **[P] Proposed** - available for review, not implementation authority.
- **[O] Open** - work that depends on it stops or explicitly defers it.

### Feature layer: one folder per capability

```text
specs/<NNN>-<feature-slug>/
  00-brief.md
  01-archaeology.md
  02-schema-delta.md
  03-contract.md
  04-fixtures.json
  05-ui-mockup.html
  05-ui.md
  06-plan.md
  decisions.md
  07-evidence/
  08-retrospective.md
```

Not every feature changes every layer. A no-schema feature can mark the
schema delta "none" with reasons. A backend-only feature can mark UI
artifacts "not applicable." Files remain present so omissions are explicit
rather than accidental.

---

## 4. Feature lifecycle

### State 1 - Strategic brief

The orchestrator drafts `00-brief.md`. The builder reviews it and adds
risks; the product owner approves it.

Required sections:

1. **Goal:** one sentence describing the user outcome.
2. **Claims:** capability, verdict, and blueprint anchor.
3. **Governing decisions:** links to system documents and relevant [D]/[P]/[O] items.
4. **Security classification:** affected data classes, actors, and required audit events.
5. **Evidence:** fixtures, known examples, and source requirements.
6. **Pre-mortem:** likely failure, assumption, unknown, and mitigation.
7. **Non-goals:** explicit exclusions.
8. **Documentation review:** the framework features the brief touches,
   the docs checked for each (URL and version), and anything undocumented
   listed as [O]. A brief that names a framework feature without a
   docs check is incomplete.
9. **Approval:** status, approver, and date.

A builder never writes the verdict that will judge its own work. The planner
owns verdicts; the builder may challenge them before approval.

### State 2 - Repository archaeology

`01-archaeology.md` answers:

- What already exists?
- What is reusable, extendable, new, or conflicting?
- Which architectural doors must the feature use?
- Which files will change, and who owns them?
- What is the baseline test, style, static-analysis, and build status?
- Which framework documentation was checked, and what did it say?

Archaeology produces a **documentation review table** alongside the
files-to-touch table:

| Framework feature | Doc URL and version | What the docs say | Verified? |
|---|---|---|---|
| <e.g. auth, queues, Inertia props> | <URL, version> | <behavior as documented> | yes / no, with the [O] it raises |

A feature whose framework behavior is not in the docs records that as
[O] and stops or defers; it does not guess. Undocumented behavior is
proven by a spike in Phase 0 style, not by writing production code
against it.

The artifact ends with a **files-to-touch table** and a list of protected
files the feature must not edit. In the rewrite, archaeology also covers the
old PHP app as reference: what did the old app already solve, and what is
being rebuilt rather than re-solved?

### State 3 - Council artifacts

These are produced in order because each constrains the next.

#### Schema delta

`02-schema-delta.md` states tables, fields, indexes, foreign keys,
constraints, encryption, tenant keys, retention behavior, and migration
order against the domain model. Migrations are forward-only in the beta:
a schema change is a new migration, never an edit to a landed one.

Every tenant-owned table must identify its tenant key. Every sensitive
field must identify its classification and encryption/search implications.
Accepted changes are folded into the domain model during Freeze.

#### Contract

`03-contract.md` defines:

- domain service methods and DTOs;
- routes, requests, Inertia page props, events, and jobs;
- input validation and the expected error for every invalid input;
- authorization rule for every operation;
- audit event for allow, deny, read, mutation, export, and deletion where applicable;
- idempotency and transaction boundary;
- data returned to each role and data that must never appear;
- external integration failure behavior;
- AI tool permissions and human-approval gate, if AI is involved.

Views and agents may request only what the contract exposes.

#### Fixtures

`04-fixtures.json` contains one canonical scenario for normal operation
plus adversarial cases. Fixtures must include cross-tenant users,
unauthorized matter users, restricted documents, stale versions, failed
integrations, and malformed inputs when relevant.

Use one definition only: either the JSON is loaded by test helpers/seeders
or the code fixture is canonical and the spec points to it. Do not maintain
two hand-written copies.

#### UI mockup and UI specification

A feature that adds or changes a screen requires a self-contained
`05-ui-mockup.html` showing:

- each permitted role's view;
- empty, loading, validation, denied, conflict, and success states;
- realistic data volume;
- destructive-action confirmation;
- desktop and 390-pixel layouts;
- redacted or synthetic legal data only.

`05-ui.md` maps mockup sections to React components and records any
approved deviation. The product owner approves the mockup before ticket
planning. After approval, UI changes require an updated mockup and renewed
approval. **Mockups ship as raw single-file HTML with assets baked in;
never screenshots.**

### State 4 - Implementation plan

`06-plan.md` divides the work into atomic, backend-out tickets:

> baseline → migration → model/policy/service → transport/events/jobs → UI → integration → evidence/freeze

Each ticket names files, inputs, dependencies, acceptance tests, and
forbidden edits. A ticket is complete only when its own verdict and the
standing architecture/style gates are green.

Prefer a few independently testable tickets over many tiny tickets that
cannot stand alone.

### State 5 - Execution

Builders execute tickets in order. Each agent prompt must be self-contained
and include:

- the ticket text;
- relevant contract and fixture sections;
- applicable standards;
- file ownership and forbidden files;
- required tests and commands;
- security reminders for affected data;
- the instruction to stop on an unresolved [O] item.

Agents do not receive vague assignments such as "build document management."

### State 6 - Review, merge, and deployment

- Work occurs in `feat/<slug>` branches (and separate worktrees where the
  work justifies it).
- The builder does not approve its own merge.
- CI must pass tests, formatting, static analysis, and asset build.
- Merge occurs only after required checks and review are green.
- **Merge to `main` only on Ian's go-ahead. Merges stay Ian's act.**
- Merge to `main` deploys to the development environment.
- The dev environment uses synthetic data only.
- A smoke test confirms login and the feature's critical path.
- Human review checks layout, workflow, and any output whose quality is
  not reducible to assertions. Ian reviews the rendered surface at desktop
  and 390px before the merge is requested.

### State 7 - Freeze

At Freeze:

- accepted schema changes move into the domain model;
- new UI primitives move into `ui-standards.md`;
- new security rules become architecture or matrix tests;
- decisions made during execution go into `decisions.md`;
- complex lessons go into the dev journal;
- `07-evidence/` contains verdict output and approved screenshots;
- `08-retrospective.md` records what should change before the next feature.

One fact must have one canonical home. Freeze should link rather than
duplicate.

---

## 5. Standing gates

### Security matrix

Authorization coverage is a dataset-driven test over:

> actor role × tenant × matter relationship × data class × matter state × action

Each cell asserts:

- allow or deny;
- expected HTTP behavior without existence leakage;
- expected audit event;
- absence of restricted seeded strings in HTML, JSON, mail, queue payloads,
  logs, exports, and error messages.

Baseline actors should include organization administrator, attorney,
paralegal/staff, client or external collaborator, system operator,
other-tenant user, and guest. Final role names remain an architecture
decision.

### Architecture laws

The first architecture tests should enforce these proposed doors:

1. **Tenant and matter authorization:** one policy layer determines matter access.
2. **Audit:** application code writes audit events only through the audit logger.
3. **Documents:** handlers and components never call storage directly; all file operations use the document store boundary.
4. **Drafts:** UI code never mutates draft persistence directly; all changes pass through the approved drafting service.
5. **Deadlines:** no deadline calculation outside the rules engine.
6. **AI:** model providers are called only through the AI gateway; privileged tools require recorded human approval.
7. **Exports:** PDF/DOCX generation goes through the renderer/export service and is audited.
8. **Routes:** authenticated-by-default, with explicit public exceptions.
9. **Tenant keys:** tenant-owned records cannot be queried through unscoped repository paths.
10. **Secrets and protected text:** no client notification, log, or queued payload carries privileged document text unless its contract explicitly permits it.

Names are proposed; the architecture decision documents must finalize
interfaces before tests lock them.

### Quality gates

For every ticket:

```bash
cargo test
cargo fmt --check
```

For every feature and before merge:

```bash
cargo test
cargo fmt --check
cargo clippy
npm run build
```

CI uses the production database family, PostgreSQL, rather than SQLite.
A failing test is fixed at the cause. An assertion is never weakened merely
to obtain green status; if a governing decision changed, update the decision
first and then the test.

---

## 6. Testing strategy for the platform

See `docs/testing.md` for the full strategy. The layers, carried from the
old app and translated:

1. Pure unit tests (policy decisions, deadline math, retention math, draft
   state transitions, deterministic AI-tool argument validation).
2. Service and integration tests (storage/versioning, audit writes, holds,
   retention/disposition, draft revisions, rendering, search, notifications,
   sharing, provider adapters).
3. HTTP feature tests (every route: happy path, validation, guest behavior,
   authorization denial, cross-tenant denial, restricted-string leak checks).
4. Component tests (React/Inertia: stateful forms, editors, comments,
   notifications, matter activity, permission-sensitive rendering).
5. Browser journeys (small stable set: create matter; ingest and retrieve a
   document; calculate and revise a deadline; create/revise/approve/export a
   draft; share and revoke external access; apply and release a legal hold).
6. Architecture tests (executable enforcement of the doors above).
7. Schema tests (indexes, tenant keys, foreign keys, unique constraints,
   append-only tables, encrypted fields, migration compatibility).
8. AI evaluations (fixed synthetic matters; assert tool choice, allowed
   citations, provenance, schema validity, abstention, approval behavior.
   Do not assert exact prose. AI output never substitutes for deterministic
   authorization, deadlines, retention, or audit logic).

---

## 7. Agent swarm protocol

Parallel execution is allowed only when file ownership and contracts are
disjoint. Justice alone owns the Vision Systems build; parallelism comes
from Justice's own subagents. Enoch does not build Vision Systems. Task
assignment flows through Zuri. Ian decides.

### Required controls

1. **One orchestrator:** owns planning, shared interfaces, integration, and
   final verdicts.
2. **One branch and worktree per feature:** never place two builders in the
   same working tree.
3. **Approved contracts first:** parallel work starts only after shared
   interfaces are frozen.
4. **Ownership map:** every wave lists agent-owned directories and
   orchestrator-owned files.
5. **Shared files are protected:** route registration, service bindings,
   shared layouts, core enums, and migration ordering belong to the
   orchestrator unless explicitly delegated.
6. **Integration tickets are explicit:** a "droppable" component is not
   silently wired into another agent's page.
7. **Independent review:** the builder does not certify its own merge.
8. **CI is the referee:** local success does not override merged-branch gates.
9. **No opportunistic cleanup:** baseline debt is either scoped into the
   brief or left alone.
10. **Stop on contract drift:** if implementation reveals a contract error,
    update and reapprove the relevant artifact before continuing.

### Example ownership map

| Worker | Owns | Must not edit |
|---|---|---|
| Identity | auth, orgs, invitations | drafting, documents |
| Documents | document domain, storage adapter | matter UI, routes |
| Matters | matter domain and screens | storage internals |
| Infrastructure | CI, deploy scripts | domain behavior |
| Orchestrator | shared routes, bindings, integration | feature internals |

The actual first wave should remain smaller than this example until the base
repository, namespaces, and architecture tests are stable.

---

## 8. Drafting-specific stop gate

Drafting is the one area that should not be distributed until its mechanics
are decided. Before creating drafting tickets, approve
`docs/drafting-architecture.md` with answers to the questions listed there.
No framework or AI SDK decision resolves these questions by itself.

---

## 9. Build sequence for the rewrite

This replaces the old app's Phase 0–5 sequence. The rewrite roadmap governs
the order (phases 0–6); this section states the dependency order inside it.

### Phase 0 - Prove the ground (spike only, no product code)

Gap report on Laravel Rust against what the current app uses; OpenUI
evaluation; agent-service decision (keep the Python ADK service or port it).
**Exit verdict:** a written gap report and Ian's go-ahead. No phase starts
without it.

### Phase 1 - Landing page

Public landing for Vision Systems, rebuilt on the new stack.

### Phase 2 - Authentication

Login, and invite-only registration as the current app has it. Confirm the
registration rule with Ian at the gate; do not reopen registration by
default.

### Phase 3 - Teams and organizations

Rebuild only what is not already built. Phase 0 verifies exactly what
exists before anything is rewritten.

### Phase 4 - Agentic user dashboard

Login lands on Ross first; matters, calendar, documents, the Spec 015 chat
grid, now with OpenUI rendering agent answers as live UI where that helps.

### Phase 5 - Document processing

The four pre-code decisions (schema types, granularity, processing
strategy, human post-processing) are answered before code. First vertical
slice: discovery response intake and request matching, with binary pass/fail
tests against a real document set.

### Phase 6 - Later

Disposition computation, then other vertical packs beyond Vision Law.

---

## 10. Minimal templates

### Feature brief

```markdown
# <ID> - <Feature> - Strategic brief

**Status:** DRAFT

## Goal
<One sentence>

## Claims
| ID | Capability | Verdict | Blueprint anchor |
|---|---|---|---|
| C-01 | <capability> | <named binary test> | <requirement ID> |

## Governing decisions
- [D] <approved decision>
- [O] <unresolved question> → <stop condition>

## Security and audit
- Actors:
- Data classes:
- Allow events:
- Denial events:
- Leak sentinels:

## Evidence and fixtures
<canonical test scenario and source evidence>

## Pre-mortem
- Failure:
- Assumption:
- Unknown:
- Mitigation:

## Non-goals
<explicit exclusions>

## Approval
- [ ] Product owner approved
```

### Archaeology result

```markdown
| Thing | Location | Verdict | Constraint |
|---|---|---|---|
| <code or artifact> | <path> | REUSE / EXTEND / NEW / CONFLICT | <constraint> |

## Files to touch
| File | Action | Owner | Reason |
|---|---|---|---|
| <path> | create/edit | <worker> | <reason> |

## Protected files
- <path and reason>

## Baseline
- Tests:
- Architecture tests:
- cargo fmt:
- cargo clippy:
- Asset build:
```

### Ticket

```markdown
## Ticket N - <Outcome>

**Files:** <owned files>
**Inputs:** contract sections, fixture cases
**Dependencies:** earlier tickets only
**Forbidden edits:** <protected files>

### Work
- [ ] <implementation step>

### Verdict
- <named test>
- Architecture suite green
- cargo fmt green
- cargo clippy checkpoint, when required
```

---

## 11. Development journal

Use this journal structure:

```text
dev-journal/
  bug-fixes/
  domain-knowledge/
  progress/
```

- **Bug fixes:** symptom → root cause → fix → guard. No guard, no completed fix.
- **Domain knowledge:** topic-named, durable findings not already in formal docs.
- **Progress:** done → in progress → next → decisions and open threads.

Formal decisions stay in the system and feature documents; the journal links
to them rather than replacing them.

---

## 12. Approval checklist before coding

The following should be approved before the first feature swarm begins:

- [ ] Laravel Rust repository is confirmed (this repo).
- [ ] Product blueprint and decision ledger have canonical homes.
- [ ] Tenant model and matter authorization boundary are decided.
- [ ] User onboarding is invitation-based or otherwise explicitly decided.
- [ ] Audit event model and append-only rule are decided.
- [ ] Document store boundary and initial storage adapter are decided.
- [ ] CI, branch protection, independent review, and dev deployment are operational.
- [ ] Synthetic seed matter and adversarial authorization fixtures exist.
- [ ] Drafting work is held until `drafting-architecture.md` is approved.
- [ ] Initial feature briefs have verdicts written by the orchestrator and approved by the product owner.
- [ ] Documentation review is recorded for every framework feature the briefs touch (doc URL and version; undocumented items are [O], not guesses).
- [ ] Phase 0 gap report is written and Ian has given the go-ahead.

## 13. Immediate next artifacts

To start building, produce these in order:

1. `docs/product-blueprint.md`
2. `docs/decisions.md`
3. `specs/001-identity-tenancy/00-brief.md`
4. `specs/INFRA-001-ci-deploy/00-brief.md`
5. `specs/002-matter-document-skeleton/00-brief.md`

Execution begins with repository/CI bootstrap and identity/tenancy; the
matter-document skeleton follows once those interfaces are fixed.

---

## Source record

Ported Dec 3, 2026 from the old PHP app's `docs/Build_Protocol.md`
(decided 2026-10-06, `/opt/vl-spec013`) and adapted to Laravel Rust per
the translation map in §2. The order of work, the gates, and the decision
discipline are unchanged. The old app's RFI-specific passages (Georgia DOT
eRFI-002022-2027, closed Oct 28, 2026) were not carried over; the RFI
requirements matrix stays in the old repo as archive.

Amended Dec 3, 2026 at Ian's direction: documentation review is now a
named step (foundation rule, brief section 8, archaeology table, approval
checklist) so features are built to the version-matched Laravel Rust docs,
not from memory or guesswork.
