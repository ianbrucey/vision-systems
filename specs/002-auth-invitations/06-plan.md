# 002 - Auth and Invite-Only Registration - Plan

Tickets are atomic and backend-out. Each ticket ends with its verdict.

## T-01 — Schema: organizations, invitations, users extension

- Forward-only migrations 0003 (organizations + System seed), 0004
  (invitations), 0005 (org_id, role on users).
- `cargo test` green; migrations run on a fresh test database.
- **Verdict:** C-01..C-07 need the tables; this ticket enables them.

## T-02 — Models and domain logic

- `Organization` and `Invitation` models with factories; `User` extended
  with `org_id`, `role`, `MustVerifyEmail`, `From<&User> for Address`.
- `src/actions/invitations.rs`: issue (token, SHA-256 hash, 7-day expiry),
  validate (identical 404 for every bad state), accept (email binding,
  mark accepted in one transaction), revoke (pending only, idempotent).
- Unit tests on the action layer.
- **Verdict:** S2-D01, S2-D02 implemented.

## T-03 — Auth handlers and pages

- Login, logout, register (invite-only), forgot/reset password, verify
  notice/resend/verify, dashboard. Inertia shared auth props.
- React pages: `auth/Login`, `auth/Register`, `auth/ForgotPassword`,
  `auth/ResetPassword`, `auth/VerifyEmail`, `Invitations/Show`,
  `Dashboard`. Mobile-first; verified at 390px and desktop.
- **Verdict:** C-03, C-06, C-07.

## T-04 — Admin invitations

- `admin/invitations` index, store, destroy behind the invitation policy.
  `InvitationMail` mailable and mail view. One-time accept link flash.
- React page `admin/Invitations`.
- **Verdict:** C-05, C-04 (admin surface), S2-D04.

## T-05 — First-admin bootstrap

- `vision-systems setup:admin` console command (S2-D05). First org and
  first admin only; `VISION_SETUP_PASSWORD` or a one-time reset URL
  printed to the terminal.
- Creates Ian's account `ian.b@justicequest.pro` on the staging deploy.
- **Verdict:** first-admin bootstrap; Ian's first login path documented
  in `03-contract.md` and the final report.

## T-06 — Full-stack tests and gates

- `tests/auth.rs` covering the S2 pass bar: valid invite registers, no
  invite rejected, login persists, expired/revoked token 404s, non-admin
  cannot create invites; plus password reset and unverified-login
  rejection.
- `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets
  -D warnings`, `npm run build` all green.
- **Verdict:** S2 pass bar met or the spike fails honestly.

## T-07 — Staging deploy and verification

- Deploy the S2 build to lax staging port 3101 (systemd
  `vision-rust-s1.service`); PHP preview on 3100, agent on 8100, and
  production PHP on 8201 untouched.
- Live check: login page renders, invite flow works end to end, Ian's
  account can sign in.
- **Verdict:** spike verified on the target host, not just in tests.

## T-08 — Commit, push, report

- Commit on `feat/spike-s2`, push to origin. No merge, no pull request.
- Report to Ian: what was built, the invite flow, Ian's account and
  first-login path, test results, open calls (mockup approval, S2-D07
  audit deferral, S2-D08 2FA/passkeys unconfirmed).
