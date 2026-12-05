# 002 - Auth and Invite-Only Registration - Strategic brief

**Status:** APPROVED (Ian, Dec 4, 2026, in chat: "go ahead" on S2; landing page approved in parallel)

## Goal

A user can sign in to the Vision Systems Rust app only through an invitation, and Ian has a first admin account to test with.

## Claims

| ID | Capability | Verdict | Blueprint anchor |
|---|---|---|---|
| C-01 | A user registers only with a valid invitation token | `tests/auth.rs`: valid invite registers, account created in the invite org with the invite role | Product blueprint: invite-only registration |
| C-02 | Registration without a valid invitation is rejected | `tests/auth.rs`: no token, unknown token, and wrong-email token all rejected | Same |
| C-03 | A registered, verified user can log in and stay logged in | `tests/auth.rs`: login redirects to dashboard, session persists across a second request | Same |
| C-04 | Invalid, expired, revoked, and accepted tokens all return an identical 404 | `tests/auth.rs`: four states, one response shape | Old app 004-D08: no enumeration |
| C-05 | Only an org admin can create or revoke invitations | `tests/auth.rs`: non-admin create and revoke denied; admin create lists the invite | Old app: admin area, org-scoped |
| C-06 | A user can reset a forgotten password by email | `tests/auth.rs`: reset link issued, new password logs in | Framework passwords guide |
| C-07 | An unverified account can log in, but cannot reach any page until verified | `tests/auth.rs`: unverified login succeeds, dashboard redirects to the verify notice; the verify link then completes verification | Framework verification guide; old app Fortify login (no verification check) |

## Governing decisions

- [D] RW-D05: build now on the Laravel Rust 0.x beta.
- [D] RW-D06: Phase 2 ships without two-factor authentication and passkeys.
- [D] RW-D04: hosting is lax; the Rust build takes over port 3100 when ready. S2 deploys to the staging port 3101, the PHP preview on 3100 is untouched.
- [D] The old PHP app's invitation model carries over: 7-day single-use invitations, SHA-256 token hash stored, plaintext token shown once and mailed, email-bound acceptance.
- [O] 2FA/passkeys existence in Laravel Rust: deferred per RW-D06, not a spike question.
- [O] Roles/permissions package for Rust: not decided; S2 uses a plain `role` string on the user, matching the old app's role names. The policy layer stays the home for authorization.

## Security and audit

- Actors: guest, unverified user, verified user, org admin.
- Data classes: credentials (password hash, remember token, invitation token hash) are never serialized, never logged, never rendered to a page.
- Allow events: login, logout, registration via invite, invite created, invite accepted, invite revoked, password reset, email verified.
- Denial events: failed login, uninvited registration attempt, bad-token invite lookup, non-admin invite attempt. (Audit logging itself lands in S3; S2 records the events in the decisions log and writes them through the audit logger only once it exists. For this spike, denials are asserted in tests, not yet persisted as audit events.)
- Leak sentinels: invitation token hash, password hash, remember token, reset token must never appear in HTML, JSON, logs, or mail bodies except the accept/reset link in the invitee's own email.

## Evidence and fixtures

- Old app reference (read-only, lax): `Admin/InvitationController`, `InvitationController`, `InvitationService`, `RegisteredUserController`, `invitations` migration, `PermissionMatrixSeeder::MATRIX`.
- Framework docs (version-matched, laravel-rust 0.2.0, bundled in the crate): `authentication.md`, `passwords.md`, `verification.md`, `models.md`, `model-relationships.md`, `migrations.md`, `console.md`, `mail.md`. See `01-archaeology.md` for the docs-review table.
- Fixtures: one org, one org admin, one pending invitation, one expired invitation, one revoked invitation, one accepted invitation, one unverified user, one verified user.

## Pre-mortem

- Failure: the beta's auth API differs from the docs (beta drift). Mitigation: the spike pins laravel-rust 0.2.0 and tests the actual behavior; any drift is recorded, not worked around silently.
- Assumption: the session guard plus `MustVerifyEmail` is enough to enforce verified-only login. Mitigation: the login handler checks verification explicitly and the test proves it.
- Unknown: whether the framework's `Passwords` extractor works with the log mailer and the database cache store on staging. Mitigation: proven live on the staging deploy, not just in tests.
- Unknown: mail delivery on staging is log-only, so Ian cannot receive a reset email. Mitigation: the setup command prints a one-time reset link to the server console for first login; see `03-contract.md`.

## Non-goals

- Teams, matters, documents, roles/permissions tables, audit events persistence (S3).
- Two-factor authentication and passkeys (RW-D06).
- OAuth/social login.
- The landing page (parallel work, separate worktree).
- Taking over port 3100 (that is a later phase gate).

## Documentation review

See `01-archaeology.md`: every framework feature used is checked against the version-matched docs (URL and version recorded); anything undocumented is listed as [O].

## Approval

- [x] Product owner approved (Ian, Dec 4, 2026, in chat)
