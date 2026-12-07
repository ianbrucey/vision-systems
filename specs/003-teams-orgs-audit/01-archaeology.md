# 003 - Teams, Organizations, Policies, Audit - Archaeology

## REUSE / EXTEND / NEW / CONFLICT

| Thing | Location | Verdict | Constraint |
|---|---|---|---|
| `Organization` model, System org seed | `src/models/organization.rs`, migration `000003` | REUSE | Already has `SYSTEM_ID`, `system_id()`; never listed, never assignable |
| `User` model, `org_id`, `role`, `is_org_admin()` | `src/models/user.rs` | EXTEND | Add `teams` `belongs_to_many` relationship; role string stays (S3-D03) |
| `Invitation` model and policy | `src/models/invitation.rs` | EXTEND | Policy pattern is the template for Team/AuditEvent policies; wire denial auditing into the admin handlers (S3-D07) |
| Auth handlers (login, register, reset, verify) | `src/http/handlers/auth.rs`, `verification.rs` | EXTEND | Add audit logging calls; no behavior change to the flows themselves |
| Admin invitations handlers | `src/http/handlers/admin/invitations.rs` | EXTEND | Add audit logging (created/revoked/denied); no behavior change |
| `Authenticate`, `RequireVerifiedEmail` middleware | `src/routes/web.rs` | REUSE | New admin routes sit inside the same verified group |
| Inertia middleware, shared props | `src/http/middleware/handle_inertia_requests.rs` | REUSE | No new shared props needed |
| Authenticated layout, admin pages | `resources/js/layouts/Authenticated.tsx`, `resources/js/pages/admin/Invitations.tsx` | REUSE (patterns) | Teams and audit pages follow the same layout and table/form patterns |
| Old app Team / teams migration | `/opt/vision-law` (read-only reference) | REUSE (shape) | `teams` (uuid id, `org_id`, name, unique per org), `team_user` (composite PK, `created_at` only) |
| Old app AuditEvent / AuditLogger | `/opt/vision-law` (read-only reference) | REUSE (shape + algorithm) | Hash chain, per-org advisory lock, privileged-key blocklist, append-only trigger; `actor_id` is u64 in the rewrite (S2-D10), `ip` is text (no inet type in the Rust schema builder) |
| Old app permission matrix | `PermissionMatrixSeeder::MATRIX` | REUSE (rules) | Capability names and role mapping carried over as a Rust constant; tables deferred to S7 (S3-D03) |
| Old app MatterPolicy / AccessControl | `/opt/vision-law` (read-only reference) | REUSE (shape) | One policy layer; denials audited at the handler, not in the policy |
| Old app matter grants / document grants | `/opt/vision-law` | CONFLICT (deferred) | No matters/documents tables in the rewrite yet; grant tables deferred to S7 (S3-D04) |
| Old app roles/permissions tables | `/opt/vision-law` | CONFLICT (deferred) | Spatie-style tables deferred to S7; capability map instead (S3-D03) |
| `teams`, `team_user`, `audit_events` tables | — | NEW (in Rust) | Same table and column names as the old app where possible |
| AuditLogger sole writer | — | NEW | `src/services/audit_logger.rs`; architecture test enforces sole-write |
| Team and AuditEvent policies | — | NEW | `#[policy]` blocks alongside the models, S2 pattern |
| 2FA / passkeys | Old app has both | CONFLICT (deferred) | RW-D06: not built here |

## Documentation review

Checked Dec 7, 2026 against the docs bundled with the installed crate
(`laravel-rust 0.2.0`, `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.2.0/docs/`),
which the framework skill says match the version pinned in `Cargo.lock`.
Online mirror: https://laravel.com/rust/docs (same version).

| Framework feature | Doc URL and version | What the docs say | Verified? |
|---|---|---|---|
| Policies: `#[policy]`, `Access::allow/deny/deny_as_not_found/deny_with_status`, `before`, async policy methods returning `laravel::Result` | `docs/authorization.md`, laravel-rust 0.2.0 | Policy is a struct with a `#[policy]` impl block; `deny_as_not_found()` responds 404; `before` runs first and can short-circuit; async methods returning `Err` fail the request with 500 | Yes, in S2 code and tests; S3 extends the pattern |
| Checking abilities: `user.authorize(Policy::method, &model)`, `user.can(...)`, `()` for model-less abilities, tuple for multiple args, `#[validate(authorize(...))]` on input structs | `docs/authorization.md`, laravel-rust 0.2.0 | `authorize` aborts the handler on denial; `can` returns bool for branching; `Authorizable` is implemented for every `Authenticatable` model | Yes, in S2 code (`authorize`); `can` to be proven in S3 tests |
| Events and listeners: `#[derive(Event)]`, `#[listener]`, auto-discovery, dispatch, queued listeners, listeners in transactions | `docs/events.md`, laravel-rust 0.2.0 | Events are plain structs; listeners are auto-discovered async fns; events dispatched in a transaction wait for commit by default | Not used for audit (audit is a direct logger call, not an event); tabled as [O] for future notification fan-out |
| `#[model]`, `Uuid` keys, `#[belongs_to]`, `create!`, factories | `docs/models.md`, laravel-rust 0.2.0 | Same as S2; `Uuid` key generated (v7) on create | Yes, in S2 code |
| `#[belongs_to_many]`, join-row models, `attach`/`detach`/`sync`/`toggle`, filtered relationships | `docs/model-relationships.md`, laravel-rust 0.2.0 | `BelongsToMany<Tag>` with optional join-row model; `attach`/`detach` take models, keys, or slices; `sync` returns `SyncChanges` | To be proven in S3 tests |
| Migrations, forward-only, raw SQL via `db::query!`, `tx.driver()` branching | `docs/migrations.md`, laravel-rust 0.2.0 | No `down`, no rollback; raw SQL supported; migrations run in a transaction on Postgres | Yes, in S2 code (raw SQL seed in migration 000003) |
| Schema builder: `char`/`string` with `.length(n)`, `jsonb`, `uuid`, `timestamps()`, `table.primary([...])`, `table.unique([...])`, `table.index([...])`, `foreign_uuid(...).constrained()` | `docs/schema.md`, laravel-rust 0.2.0 | Column types and index/constraint methods as listed; no `inet` column type exists | Yes for the used types; `inet` absent, so `audit_events.ip` is text (recorded in 02-schema-delta.md) |
| Raw queries: `db::query!` with `{var}` parameter binding, `.select_one()`, `.scalar()`, `db::transaction`, `db::after_commit`, `outside_transaction()` | `docs/database.md`, laravel-rust 0.2.0 | `{var}` binds as a query parameter, never injects; `db::transaction` commits on `Ok`, rolls back on error; `outside_transaction()` for writes that must survive a rollback, explicitly named for audit entries | To be proven in S3 tests |
| Validation: typed input structs, `#[validate(...)]`, `one_of`, `exists`, `unique` | `docs/validation.md`, laravel-rust 0.2.0 | Same as S2 | Yes, in S2 code |
| Testing: `#[laravel::test]`, isolated full-stack tests, `mail::fake()`, `refresh_database()` | `docs/testing.md`, laravel-rust 0.2.0 | Same as S2; tests run against Postgres | Yes, in S2 code |
| First-party roles/permissions package | No official doc found | Policies ship in the framework; no roles package confirmed | No. [O]; S3 uses the capability map (S3-D03) |
| 2FA / passkeys in Laravel Rust | No official doc found | Not confirmed in any checked doc | No. [O], deferred by RW-D06 |

## Files to touch

| File | Action | Owner | Reason |
|---|---|---|---|
| `database/migrations/0001_01_01_000006_create_teams_tables.rs` | create | S3 | `teams` + `team_user` tables |
| `database/migrations/0001_01_01_000007_create_audit_events_table.rs` | create | S3 | `audit_events` table + append-only trigger (raw SQL) + REVOKE |
| `src/models/team.rs` | create | S3 | Team model, `belongs_to_many` members, policy, factory |
| `src/models/audit_event.rs` | create | S3 | AuditEvent model (append-only guards), factory |
| `src/models/user.rs` | edit | S3 | Add `teams` relationship |
| `src/models/organization.rs` | edit | S3 | Add `teams`/`audit_events` relations (read-only helpers) |
| `src/models/mod.rs` | edit | S3 | Re-export new models and policies |
| `src/services/audit_logger.rs` | create | S3 | Sole writer: hash chain, advisory lock, blocklist |
| `src/services/capabilities.rs` | create | S3 | Capability map mirroring the old MATRIX + `has_capability` check |
| `src/services/mod.rs` | create | S3 | Module root for services |
| `src/http/handlers/admin/teams.rs` | create | S3 | Team list, create, detail, rename, delete, add/remove member |
| `src/http/handlers/admin/audit_events.rs` | create | S3 | Audit log list (org-scoped, filtered) |
| `src/http/handlers/admin/mod.rs` | edit | S3 | Register the new handler modules |
| `src/http/handlers/auth.rs` | edit | S3 | Audit login/logout/register/reset/verify outcomes |
| `src/http/handlers/verification.rs` | edit | S3 | Audit email verification |
| `src/http/handlers/admin/invitations.rs` | edit | S3 | Audit invite create/revoke/denials |
| `src/http/handlers/invitations.rs` | edit | S3 | Audit invite acceptance |
| `src/routes/web.rs` | edit | S3 | Admin teams + audit-events routes |
| `resources/js/pages/admin/Teams.tsx` | create | S3 | Admin team list and create form |
| `resources/js/pages/admin/TeamDetail.tsx` | create | S3 | Team detail: members, add/remove, rename, delete |
| `resources/js/pages/admin/AuditEvents.tsx` | create | S3 | Audit log list with filters and payload detail |
| `resources/js/types.ts` | edit | S3 | Page prop types for the new pages |
| `resources/js/layouts/Authenticated.tsx` | edit | S3 | Admin navigation links (Teams, Audit Log) for org admins |
| `tests/teams.rs` | create | S3 | Teams pass-bar tests |
| `tests/audit.rs` | create | S3 | Audit pass-bar tests |
| `tests/architecture.rs` | create | S3 | Sole-writer door: only AuditLogger touches `audit_events` |
| `specs/003-teams-orgs-audit/*` | create | S3 | This spec |
| `docs/decisions.md` | edit | S3 | S3 verdict and new decisions |
| `dev-journal/progress/2026-12-07-spike-s3.md` | create | S3 | Progress journal |

## Protected files

- `database/migrations/0001_01_01_000000` through `0001_01_01_000005`
  (landed in S1/S2; forward-only, never edit)
- `src/models/user.rs` password/remember-token `#[serde(skip)]` (never
  remove)
- `src/models/invitation.rs` token-hash `#[serde(skip)]` (never remove)
- `src/app.rs` auth guard registration shape (extend the routing, do not
  rewire the guard)
- `/opt/vision-law`, `/opt/vl-spec013` on lax (read-only reference; never
  write)
- `/opt/vision-rust-s1/.env` on lax (direct staging access config;
  preserve exactly, never overwrite)
- Port 3100 (PHP preview) and the agent service on 8100 (untouched; S3
  deploys to staging 3101)

## Baseline

- Tests: 19 passed (14 auth + 4 landing + 1 api), 0 failed
- `cargo fmt --check`: clean
- `cargo clippy --all-targets -- -D warnings`: clean
- Asset build (`npm run build`): green
- Staging: lax `vision-rust-s1.service` on port 3101, Postgres
  `vision_rust_s1`, directly reachable at `http://172.235.37.44:3101`
  (SERVER_HOST=0.0.0.0, APP_URL=http://172.235.37.44:3101),
  no queue worker, mail log-only
