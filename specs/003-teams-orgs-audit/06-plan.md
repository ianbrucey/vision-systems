# 003 - Teams, Organizations, Policies, Audit - Plan

Tickets are atomic and backend-out. Each ticket ends with its verdict.

## T-01 — Schema: teams, team_user, audit_events

- Forward-only migrations 0006 (`teams` + `team_user`) and 0007
  (`audit_events` + append-only trigger + REVOKE).
- `cargo test` green; migrations run on a fresh test database.
- **Verdict:** C-01..C-05, C-09 need the tables; this ticket enables them.

## T-02 — Models, policies, capabilities

- `Team` model with `belongs_to_many` members, `TeamPolicy`
  (`view_any`, `create`, `view`, `update`, `update_members`,
  `delete`); `AuditEvent` model with updating/deleting guards,
  `AuditEventPolicy::view_any`, `OrganizationPolicy::view`;
  `User` gains the `teams` relationship.
- `src/services/capabilities.rs`: capability map mirroring the old
  MATRIX plus `has_capability`.
- Unit tests on the policy decisions and the capability map.
- **Verdict:** C-04, C-07 (policy layer), S3-D01, S3-D03.

## T-03 — AuditLogger sole writer

- `src/services/audit_logger.rs`: payload blocklist, org resolution
  (explicit → actor → System), per-org advisory lock, hash chain,
  canonical JSON, single transaction.
- `tests/architecture.rs`: no file other than the logger inserts into
  `audit_events` (source scan).
- Tests: genesis row hashes, chain verification across several writes,
  concurrent writers produce one chain, privileged keys rejected,
  System-org attribution for actorless events.
- **Verdict:** C-05, C-06 (logger), C-08, S3-D05, S3-D06.

## T-04 — Team handlers and pages

- `admin/teams` index, store, show, update (rename), destroy,
  add_member, remove_member behind `TeamPolicy`, with the denial-audit
  pattern (`can` → log denial → 404).
- React pages `admin/Teams`, `admin/TeamDetail`; admin nav links in
  `AuthenticatedLayout` for org admins. Mobile-first; verified at
  390px and desktop.
- **Verdict:** C-01, C-02, C-03, C-04.

## T-05 — Audit log page

- `admin/audit-events` index behind `AuditEventPolicy::view_any`,
  org-scoped, newest first, 25 per page, `event` and `actor` filters.
- React page `admin/AuditEvents` with filter form and payload detail.
- **Verdict:** C-07, C-09.

## T-06 — Audit wiring into existing flows

- Login/logout/register/reset/verify handlers log their allow events;
  failed login logs `auth.login.failed`; admin invitation handlers log
  create/revoke and denials; invite acceptance logs
  `invitation.accepted`.
- No flow behavior changes; only audit calls are added.
- **Verdict:** C-06 (wiring), C-10 (denials audited).

## T-07 — Full-stack tests and gates

- `tests/teams.rs` and `tests/audit.rs` covering the S3 pass bar:
  team CRUD and membership rules, cross-org 404s, audit persistence
  and chain, denial auditing, audit log access, System org exclusion,
  and the S2 pass bar still green.
- `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets
  -- -D warnings`, `npm run build` all green.
- **Verdict:** S3 pass bar met or the spike fails honestly.

## T-08 — Staging deploy and verification

- Deploy the S3 build to lax staging port 3101 (systemd
  `vision-rust-s1.service`); PHP preview on 3100, agent on 8100, and
  production PHP on 8201 untouched. Preserve
  `/opt/vision-rust-s1/.env` exactly (direct-access config).
- Live check: login works, team create/member add works end to end,
  audit log lists the events, a cross-org denial is audited.
- **Verdict:** spike verified on the target host, not just in tests.

## T-09 — Commit, push, report

- Commit on `feat/spike-s3`, push to origin. No merge, no pull request.
- Report to Ian: what was built, the team and audit flows, test
  results, open calls (S3-D03/S3-D04 deferrals to S7, mockup approval).
