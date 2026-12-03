# Vision Systems - Testing Strategy

**Status:** [D] Decided 2026-12-03 - ported from the old PHP app's testing
strategy (Build Protocol §5) and translated to the Rust stack. The layers
are unchanged; the tools changed.

## The suite rule

**The suite passes only if it shows no failures beyond a named baseline.**
The baseline is recorded here and in `docs/decisions.md`, with the exact
failing tests named. A ticket's suite run passes if it shows no failures
beyond the named baseline. Diagnosing and repairing baseline failures is a
separate ticket, never folded into an unrelated feature.

The new repo starts with an empty baseline: the suite is green from the
first commit, and any failure must be named and recorded before work
continues past it. (In the old app, the baseline at the end was 4 failures,
all pre-existing calendaring: 013-D12 named 3, and a fourth calendaring
failure appeared by the final build. That baseline does not carry over; it
belongs to the old codebase.)

**Never weaken or skip an assertion to get green.** Fix the cause, or
update the decision doc first, then the test.

## Tooling

| Old (PHP app) | New (Laravel Rust) | Gate |
| --- | --- | --- |
| Pest / PHPUnit | `cargo test` | `cargo test` green |
| Pint (`preset: laravel`) | `cargo fmt` | `cargo fmt --check` green |
| PHPStan level 7 (+ Larastan) | `cargo clippy` | `cargo clippy` clean on the project's lint set |
| Vite asset build | Frontend build (`npm run build`, or the Laravel Rust default) | Build green |
| PostgreSQL (never SQLite) | PostgreSQL (never SQLite) | Tests run against PostgreSQL |

[O] Open: whether an additional Rust test harness is adopted beyond
`cargo test`, and which frontend test runner covers the React/Inertia side
(Vitest or similar). Phase 0 decides and records the choice here. Do not
assume a runner exists until it is verified in the repo.

Tests run against PostgreSQL, not SQLite. Test-only weakenings (for
example, weaker hashing parameters in the test environment) are test-only,
are never the application's security posture, and get a dedicated test
asserting the production configuration.

**Never touch the live database.** Workers run migrations and seeds only
against dedicated test databases.

## Quality gates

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

CI runs the same gates against PostgreSQL. CI is the referee: local success
does not override merged-branch gates.

## The layers

### Layer 1 - Pure unit tests

Policy decisions, deadline math, business-day and holiday calculations,
retention calculations, draft state transitions, clause-selection rules,
and deterministic AI-tool argument validation.

### Layer 2 - Service and integration tests

Document storage/versioning, audit writes, legal holds,
retention/disposition, draft revisions, rendering, search indexing,
notifications, external sharing, and provider adapters.

### Layer 3 - HTTP feature tests

Every route: happy path, validation, guest behavior, authorization denial,
cross-tenant denial, and restricted-string leak checks.

### Layer 4 - Component tests

React/Inertia components: stateful forms, editors, comments,
notifications, matter activity, and permission-sensitive rendering.

### Layer 5 - Browser journeys

Keep a small stable set: create matter; ingest and retrieve a document;
calculate and revise a deadline; create/revise/approve/export a draft;
share and revoke external access; apply and release a legal hold.

### Layer 6 - Architecture tests

Executable enforcement of the doors in `docs/build-protocol.md` §5 and
`docs/ui-standards.md` (one policy layer for matter access; audit only
through the audit logger; storage only through the document store; drafts
only through the drafting service; no deadline math outside the rules
engine; AI only through the gateway; exports only through the renderer;
authenticated-by-default routes; tenant keys on every query; no privileged
text in notifications, logs, or payloads; UI doors on raw hex, buttons,
form controls, page titles, modals, and theme tokens).

In Rust these are tests that read source files and assert boundaries (for
example, scanning component files for raw hex values). The harness for them
is decided with the tooling question above; the doors themselves are law
now, the harness is [O].

### Layer 7 - Schema tests

Indexes, tenant keys, foreign keys, unique constraints, append-only tables,
encrypted fields, and migration compatibility. Migrations are forward-only
in the beta, so compatibility means: a migration never edits a landed
migration, and every schema change is a new forward migration.

### Layer 8 - AI evaluations

Use fixed synthetic matters and assert tool choice, allowed citations,
provenance, schema validity, abstention, and approval behavior. Do not
assert exact prose. AI output never substitutes for deterministic
authorization, deadlines, retention, or audit logic.

## Security matrix tests

Authorization coverage is a dataset-driven test over:

> actor role × tenant × matter relationship × data class × matter state × action

Each cell asserts allow or deny, expected HTTP behavior without existence
leakage, the expected audit event, and the absence of restricted seeded
strings in HTML, JSON, mail, queue payloads, logs, exports, and error
messages. Baseline actors include organization administrator, attorney,
paralegal/staff, client or external collaborator, system operator,
other-tenant user, and guest.

## Visual verification

Automated tests do not cover visual quality. Every screen is checked at
desktop width and at 390px before Ian sees it (mobile-first is a gate, not
polish). Mockups ship as raw single-file HTML with assets baked in, never
screenshots. Human review checks layout, workflow, and any output whose
quality is not reducible to assertions.

---

## Source record

Ported Dec 3, 2026 from the old PHP app's `docs/Build_Protocol.md` §5 and
§4, plus the suite-rule pattern of 013-D12. The old app's final baseline
(317 tests, 4 pre-existing calendaring failures) is recorded in
`docs/decisions.md` as history; it does not apply to this repo.
