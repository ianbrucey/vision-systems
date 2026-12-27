# 003 - Teams, Organizations, Policies, Audit - Strategic brief

**Status:** APPROVED (Ian, Dec 7, 2026, in chat: "Merge S2 and start S3")

## Goal

An org admin can organize their org into teams and see an append-only audit
trail of what happened in the org, with every action authorized by policy
and every denial recorded.

## Claims

| ID | Capability | Verdict | Blueprint anchor |
|---|---|---|---|
| C-01 | An org admin creates a team in their own org; the team appears in the admin team list | `tests/teams.rs`: admin creates, list shows it, org-scoped | Gap report §6: teams are name + org + members |
| C-02 | Team names are unique per org; a duplicate name is rejected with a validation error | `tests/teams.rs`: duplicate create fails validation | Old app teams migration: unique `(org_id, name)` |
| C-03 | Only users of the same org can be added as team members; a cross-org add is rejected | `tests/teams.rs`: same-org add succeeds, cross-org add fails | Gap report §6: `team_user` is membership only |
| C-04 | A non-admin cannot view or manage teams, and a user of another org cannot reach a team's page; both get an identical 404 | `tests/teams.rs`: non-admin and cross-org team routes 404 | S2-D04 pattern: policy denial as 404, no existence leak |
| C-05 | Audit events are persisted append-only with a hash chain; an update or delete is rejected at the database level | `tests/audit.rs`: trigger rejects UPDATE/DELETE; model guards throw; chain verifies | Old app 001-D04/001-D11: append-only trigger |
| C-06 | Every allow and denial on the new surfaces writes an audit event through the single AuditLogger | `tests/audit.rs`: rows exist for login, invite create/revoke, team create/member add/remove/delete, and denials | AGENTS.md: audit only through one logger; denials audited too |
| C-07 | An org admin can view the org audit log; any other user gets a 404 | `tests/audit.rs`: admin lists events, non-admin 404s | Old app `org.audit.view` capability |
| C-08 | Audit payloads containing privileged keys are rejected before any write | `tests/audit.rs`: password/token/hash/secret/recovery keys rejected | Old app AuditLogger blocklist |
| C-09 | The System organization is never listed and never an invite or team target | `tests/teams.rs`, `tests/audit.rs`: System org absent from lists; team create into System rejected | Gap report §6.1: System org, never listed |
| C-10 | The S2 pass bar still holds: a user outside an org cannot read that org's teams, invitations, or audit log, and the denial is audited | `tests/teams.rs` + `tests/audit.rs`: cross-org reads 404 and write a denial event | Spike plan S3 pass bar |

## Governing decisions

- [D] RW-D05: build now on the Laravel Rust 0.x beta (pinned 0.2.0).
- [D] RW-D04: hosting is lax; S3 deploys to the staging port 3101, the PHP
  preview on 3100 is untouched. Staging is directly reachable at
  `http://172.235.37.44:3101` since Dec 7 (no tunnel).
- [D] S2-D01..S2-D11 carry over: invite model, org admin check
  (`role == "org_admin"` within the user's own org), unverified users can
  log in but `RequireVerifiedEmail` gates pages, plain `role` string on the
  user.
- [D] S3-D01: teams mirror the old app exactly: name + org + members via
  `team_user`, no team roles, no team hierarchy, no team settings.
- [D] S3-D02: one org per user stands (014-D02, formally [O] but the
  standing rule). Nothing in S3 assumes multi-org.
- [D] S3-D03: roles/permissions rules are ported as a capability map
  (a Rust constant mirroring the old app's `PermissionMatrixSeeder::MATRIX`),
  checked through policies. The Spatie-style roles/permissions tables are
  deferred to S7 (full schema port).
- [D] S3-D04: matter grants and document grants tables are deferred to S7:
  no matters or documents tables exist in the rewrite yet, so their
  foreign keys would dangle. The policy layer is shaped so grants plug in
  at S7.
- [D] S3-D05: audit shape mirrors the old app: hash-chained rows, per-org
  advisory lock, privileged-key payload blocklist, append-only trigger plus
  model guards plus REVOKE.
- [D] S3-D06: `AuditLogger` is the sole writer of `audit_events`.
  Application code never inserts into the table directly; an architecture
  test enforces it.
- [D] S3-D07: audit wiring covers the flows that exist today (auth,
  invitations, teams). Denials on the new surfaces are audited at the
  handler, which checks `can` first, logs the denial, then returns 404.
- [D] S3-D08: `audit_events.matter_id` has no foreign key until S7, the
  same as `invitations.matter_id` in S2.
- [D] S3-D09: no new organization CRUD in S3. Organizations are created
  by `setup:admin` only; the admin surface lists teams and the audit log,
  not org settings.
- [D] S3-D10: the audit log page is org-admin only (`org.audit.view`
  capability). Payloads are shown to the org admin in the row detail.
- [O] 2FA/passkeys existence in Laravel Rust: deferred per RW-D06, not
  built here.
- [O] Whether a first-party roles package exists for Rust: not decided;
  S3 uses the capability map (S3-D03). The policy layer stays the home
  for authorization.

## Security and audit

- Actors: guest, unverified user, verified user, org admin, other-org user.
- Data classes: team membership (internal), audit payloads (internal;
  must never contain credentials, tokens, hashes, or privileged text).
  Audit rows are append-only and readable only by the owning org's admin.
- Allow events: `auth.login`, `auth.logout`, `auth.email.verified`,
  `auth.password.reset`, `user.registered`, `invitation.created`,
  `invitation.accepted`, `invitation.revoked`, `team.created`,
  `team.updated`, `team.deleted`, `team.membership.added`,
  `team.membership.removed`.
- Denial events: `auth.login.failed`, `invitation.create.denied`,
  `invitation.view.denied`, `team.view.denied`, `team.manage.denied`,
  `audit.view.denied`.
- Leak sentinels: password hash, remember token, invitation token hash,
  reset token, recovery codes must never appear in HTML, JSON, logs, mail,
  or audit payloads. The logger rejects payload keys matching `password`,
  `secret`, `token`, `hash`, `recovery` (case-insensitive, any depth).

## Evidence and fixtures

- Old app reference (read-only, lax `/opt/vision-law`): `Team`,
  `Organization` (SYSTEM_ID, `system()`), `AuditEvent`,
  `AuditLogger` (hash chain, advisory lock, blocklist),
  `MatterGrant`, `DocumentGrant`, `PermissionMatrixSeeder::MATRIX`,
  `MatterPolicy`/`AccessControl`, `Admin/AuditEventController`,
  migrations `020005_create_teams_tables`,
  `020006_create_permission_tables`, `020008_create_matter_grants_table`,
  `020009_create_audit_events_table`,
  `021000_add_audit_append_only_trigger`,
  `010008_create_document_grants_table`.
- Framework docs (version-matched, laravel-rust 0.2.0, bundled in the
  crate): `authorization.md`, `events.md`, `models.md`,
  `model-relationships.md`, `migrations.md`, `schema.md`,
  `database.md`, `validation.md`, `testing.md`. See `01-archaeology.md`
  for the docs-review table.
- Fixtures: two orgs (A with admin, attorney, paralegal; B with admin),
  one team in org A with two members, one cross-org user, one pending
  invitation per org. Canonical scenario is implemented by test helpers
  in `tests/teams.rs` and `tests/audit.rs` (S2 precedent: no separate
  fixtures file; the helpers are the executable scenario).

## Pre-mortem

- Failure: the beta's policy or `belongs_to_many` API differs from the
  docs (beta drift). Mitigation: the spike pins laravel-rust 0.2.0 and
  tests the actual behavior; any drift is recorded, not worked around
  silently.
- Failure: two concurrent audit writers fork the hash chain.
  Mitigation: the per-org advisory lock inside the logging transaction,
  as in the old app; a test writes concurrently from two tasks and
  verifies one chain.
- Assumption: the framework's `db::transaction` + raw `SELECT
  pg_advisory_xact_lock(hashtext(?))` works as documented.
  Mitigation: proven by the concurrent-write test, not assumed.
- Unknown: whether `authorize` on a denied policy can be observed for
  audit without duplicating the check. Mitigation: handlers check `can`
  first, log the denial, then return 404; the policy stays the single
  source of truth for the decision.
- Unknown: whether the audit trigger survives `migrate:fresh` on the
  test harness (raw SQL in a migration). Mitigation: the trigger test
  runs against the refreshed test database.

## Non-goals

- Matter grants and document grants tables (S7).
- Roles/permissions tables (S7); the capability map is the S3 rulebook.
- Team roles, team hierarchy, team settings, team admins.
- Organization CRUD or settings UI.
- Two-factor authentication and passkeys (RW-D06).
- Taking over port 3100 (a later phase gate).
- Email delivery of audit digests or notifications.

## Documentation review

See `01-archaeology.md`: every framework feature used is checked against
the version-matched docs (URL and version recorded); anything undocumented
is listed as [O].

## Approval

- [x] Product owner approved (Ian, Dec 7, 2026, in chat: "Merge S2 and
  start S3")
