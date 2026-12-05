# 002 - Auth and Invite-Only Registration - Archaeology

## REUSE / EXTEND / NEW / CONFLICT

| Thing | Location | Verdict | Constraint |
|---|---|---|---|
| `User` model, session guard | `src/models/user.rs`, `src/app.rs` | EXTEND | Add `org_id` (uuid, nullable), `role` (string, nullable); derive `MustVerifyEmail`; implement `From<&User> for Address` |
| `users` migration | `database/migrations/0001_01_01_000000_create_users_table.rs` | EXTEND (forward-only) | New migration adds `org_id` and `role`; never edit the landed migration |
| Session guard registration | `src/app.rs` | REUSE | Already registered: `auth.session::<model::Users<User>>()` |
| Inertia middleware, shared props | `src/http/middleware/handle_inertia_requests.rs` | EXTEND | Share the authenticated user (id, name, email, org) to pages |
| Welcome page and routes | `src/routes/web.rs`, `resources/js/pages/Welcome.tsx` | EXTEND | `/` stays public; dashboard becomes the authed home |
| Old app invitation model | `/opt/vision-law` (read-only reference) | REUSE (shape) | 7-day TTL, SHA-256 token hash, email-bound accept, identical 404 for bad tokens, org-scoped admin |
| Old app roles | `PermissionMatrixSeeder::MATRIX` | REUSE (names) | `org_admin`, `attorney`, `paralegal`, `outside_counsel`, `viewer`, `template_editor` (plus `org_admin` is the admin check) |
| Old app registration | `RegisteredUserController` | REUSE (behavior) | No auto-login; fresh registration ends pending verification |
| `organizations`, `invitations` tables | Old app migrations | NEW (in Rust) | Same table and column names as the old app where possible; `organizations.settings` is JSONB, `invitations` has `created_at` only |
| Auth pages, password reset, verification | Framework | NEW | Login, register, forgot/reset password, verify notice/resend/verify, logout, dashboard |
| Audit events | S3 scope | NEW (deferred) | No audit logger yet; S2 asserts denials in tests and records the gap in `decisions.md` |
| 2FA / passkeys | Old app has both | CONFLICT (deferred) | RW-D06: Phase 2 ships without them; do not build them here |

## Documentation review

Checked Dec 4, 2026 against the docs bundled with the installed crate
(`laravel-rust 0.2.0`, `~/.cargo/registry/src/index.crates.io-*/laravel-rust-0.2.0/docs/`),
which the framework skill says match the version pinned in `Cargo.lock`.
Online mirror: https://laravel.com/rust/docs (same version).

| Framework feature | Doc URL and version | What the docs say | Verified? |
|---|---|---|---|
| Session guard, `Auth::attempt`, `login`, `logout`, `Authenticated`, `Authenticate`, `RedirectIfAuthenticated`, page markers | `docs/authentication.md`, laravel-rust 0.2.0 | Guard registered with `auth.session::<model::Users<User>>()`; `attempt` regenerates session and returns validation error on bad credentials; `#[laravel::auth::page(login)]` marks the login page; `Redirect::intended` returns to the pre-login URL | Yes, in code and tests |
| `MustVerifyEmail`, `EmailVerification`, `RequireVerifiedEmail`, `has_verified_email` | `docs/verification.md`, laravel-rust 0.2.0 | Derive `MustVerifyEmail`; `send_link` queues a signed link valid 60 minutes; `verify` sets `email_verified_at`; middleware redirects unverified users to the notice page | Yes, in code and tests |
| `Passwords::send_reset_link`, `reset`, `validate` | `docs/passwords.md`, laravel-rust 0.2.0 | Tokens live in the default cache store; single-use, 60 minutes; identical outcome when no user matches; `reset` returns the user; `From<&User> for Address` makes the user a mail recipient | Yes, in code and tests |
| `#[model]`, `Uuid` keys, `#[belongs_to]`, `create!`, `update!` | `docs/models.md`, `docs/model-relationships.md`, laravel-rust 0.2.0 | `Uuid` key is generated (v7) on create; `#[belongs_to]` links a foreign key column; `PasswordHash` must be `#[serde(skip)]` | Yes, in code and tests |
| Migrations, forward-only, raw SQL | `docs/migrations.md`, laravel-rust 0.2.0 | No `down`, no rollback; new forward migration for every change; raw SQL supported | Yes, in code |
| Console commands | `docs/console.md`, laravel-rust 0.2.0 | `#[command("name")]` on an async fn; `&mut Console` for output; commands discovered automatically | Yes, in code |
| Mailables, `mail::to`, `queue`, `mail::fake` | `docs/mail.md`, laravel-rust 0.2.0 | `#[derive(Mailable)]` renders a view; `queue` needs a worker; `mail::fake()` captures queued mail in tests | Yes, in code and tests |
| Rate limiting login attempts | `docs/authentication.md` (throttling) + `docs/rate-limiting.md`, laravel-rust 0.2.0 | `Limit::per_minute(5)`, `check` before `attempt`, `hit` only on failure, `clear` on success | Yes, in code |
| 2FA / passkeys in Laravel Rust | No official doc found | Not confirmed in any checked doc | No. [O], deferred by RW-D06, not built here |
| First-party roles/permissions package | No official doc found | Policies ship in the framework; no roles package confirmed | No. [O]; S2 uses a plain `role` string and a policy check |

## Files to touch

| File | Action | Owner | Reason |
|---|---|---|---|
| `database/migrations/0001_01_01_000003_create_organizations_table.rs` | create | S2 | `organizations` table plus the System org seed row |
| `database/migrations/0001_01_01_000004_create_invitations_table.rs` | create | S2 | `invitations` table |
| `database/migrations/0001_01_01_000005_add_org_and_role_to_users.rs` | create | S2 | `org_id`, `role` on `users` |
| `src/models/organization.rs` | create | S2 | Organization model + factory |
| `src/models/invitation.rs` | create | S2 | Invitation model, token issue/validate, policy, factory |
| `src/models/user.rs` | edit | S2 | `org_id`, `role`, `MustVerifyEmail`, `From<&User> for Address` |
| `src/models/mod.rs` | edit | S2 | Re-export new models |
| `src/http/handlers/auth.rs` | create | S2 | Login, logout, register, forgot/reset password |
| `src/http/handlers/verification.rs` | create | S2 | Verify notice, resend, verify |
| `src/http/handlers/invitations.rs` | create | S2 | Invite accept page and accept action |
| `src/http/handlers/admin/invitations.rs` | create | S2 | Admin invite list, create, revoke |
| `src/http/handlers/dashboard.rs` | create | S2 | Authed home page |
| `src/actions/invitations.rs` | create | S2 | Issue/accept/revoke domain logic (token hash, expiry, email binding) |
| `src/mail.rs` | create | S2 | `InvitationMail` mailable |
| `src/console/setup_admin.rs` | create | S2 | First-org and first-admin bootstrap command |
| `src/console/mod.rs` | edit | S2 | Register the command module |
| `src/routes/web.rs` | edit | S2 | Auth, invite, admin, dashboard routes |
| `src/http/middleware/handle_inertia_requests.rs` | edit | S2 | Share the authenticated user |
| `resources/js/pages/auth/*` | create | S2 | Login, Register, ForgotPassword, ResetPassword, VerifyEmail pages |
| `resources/js/pages/Invitations/Show.tsx` | create | S2 | Invite accept page |
| `resources/js/pages/admin/Invitations.tsx` | create | S2 | Admin invite list and create form |
| `resources/js/pages/Dashboard.tsx` | create | S2 | Authed home |
| `resources/views/mail/invitation.html` | create | S2 | Invitation email body |
| `Cargo.toml` | edit | S2 | Add `sha2`, `hex`, `rand` (already transitive deps) |
| `tests/auth.rs` | create | S2 | S2 pass-bar tests |
| `specs/002-auth-invitations/*` | create | S2 | This spec |
| `docs/decisions.md` | edit | S2 | S2 verdict and new decisions |

## Protected files

- `database/migrations/0001_01_01_000000` through `0001_01_01_000002` (landed in S1; forward-only, never edit)
- `src/app.rs` auth guard registration shape (extend the routing, do not rewire the guard)
- `src/models/user.rs` password/remember-token `#[serde(skip)]` (never remove)
- `/opt/vision-law`, `/opt/vl-spec013` on lax (read-only reference; never write)
- Port 3100 (PHP preview) and the agent service on 8100 (untouched; S2 deploys to staging 3101)

## Baseline

- Tests: 2 passed (`tests/welcome.rs`, `tests/api.rs`)
- `cargo fmt --check`: clean
- `cargo clippy --all-targets -D warnings`: clean
- Asset build (`npm run build`): green
- Staging: lax `vision-rust-s1.service` on port 3101, Postgres `vision_rust_s1`, loopback-only
