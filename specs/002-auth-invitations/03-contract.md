# 002 - Auth and Invite-Only Registration - Contract

## Routes

All web routes. Guest-only pages use `RedirectIfAuthenticated`; authed
pages use `Authenticate`.

| Method and path | Handler | Auth | Purpose |
|---|---|---|---|
| GET `/login` | `auth::show_login` | Guest only, `#[laravel::auth::page(login)]` | Login form |
| POST `/login` | `auth::login` | Guest only, throttled 5/min per email+IP | Attempt; unverified users CAN log in (S2-D11: verification gates pages, not login, so the verification link stays reachable) |
| POST `/logout` | `auth::logout` | `Authenticate` | Clear session, clear Inertia history, redirect `/` |
| GET `/register` | `auth::show_register` | Guest only | Registration form; requires `?token=`; without a token it explains registration is by invitation only |
| POST `/register` | `auth::register` | Guest only | Invite-only registration (see below) |
| GET `/forgot-password` | `auth::show_forgot_password` | Guest only, `#[laravel::auth::page(reset_password)]` on the reset form | Forgot-password form |
| POST `/forgot-password` | `auth::send_reset_link` | Guest only, throttled | Identical outcome whether or not the email has an account |
| GET `/reset-password/{token}?email=` | `auth::show_reset_password` | Guest only | Reset form; validates the link first and shows an expired-link page when it is spent |
| POST `/reset-password` | `auth::reset_password` | Guest only | Reset and redirect to login |
| GET `/verify-email` | `verification::notice` | `Authenticate`, `#[laravel::auth::page(verification_notice)]` | Notice page; verified users are sent on to their intended page |
| POST `/verify-email` | `verification::resend` | `Authenticate`, throttled 6/min | Resend the verification link |
| GET `/verify-email/{id}/{hash}` | `verification::verify` | `Authenticate`, throttled 6/min, `#[laravel::auth::page(verify_email)]` | Verify the email; expired or tampered links go back to the notice page with a status message |
| GET `/invitations/{token}` | `invitations::show` | Anyone | Invite accept page; invalid/expired/revoked/accepted tokens return an identical 404 |
| POST `/invitations/{token}/accept` | `invitations::accept` | `Authenticate` + `RequireVerifiedEmail` | Accept as the signed-in user whose email matches the invite; otherwise a generic `invitation_invalid` error |
| GET `/admin/invitations` | `admin::invitations::index` | `Authenticate` + `RequireVerifiedEmail`, org admin | List the admin's org invitations (no token hash ever serialized) |
| POST `/admin/invitations` | `admin::invitations::store` | `Authenticate` + `RequireVerifiedEmail`, org admin | Create an invitation; the accept link is flashed to the session exactly once and mailed to the invitee |
| DELETE `/admin/invitations/{invitation}` | `admin::invitations::destroy` | `Authenticate` + `RequireVerifiedEmail`, org admin | Revoke a pending invitation; idempotent; accepted invitations cannot be revoked |
| GET `/dashboard` | `dashboard::show` | `Authenticate` + `RequireVerifiedEmail`, `#[laravel::auth::page(home)]` | Authed home: the user's name, org, and role; logout |

## Registration (POST /register)

Input: `name` (required, max 255), `email` (required, email, lowercased),
`password` (required, `password` rule, confirmed), `password_confirmation`,
`invitation_token` (required).

1. The token is hashed (SHA-256) and looked up. Unknown, expired, revoked,
   or already-accepted tokens fail validation on `invitation_token` with a
   generic message. No detail about which check failed.
2. The email must match the invitation's email (case-insensitive). A
   mismatch fails the same way.
3. The user is created in the invitation's org with the invitation's role,
   `email_verified_at` empty. The invitation is marked `accepted_at = now`
   in the same transaction.
4. A verification link is queued to the new user. The user is NOT logged in
   (old app C-01: unverified accounts cannot log in). Redirect to `/login`
   with status "Check your inbox to verify your email."

## Login (POST /login)

Input: `email` (required, email, lowercased), `password` (required),
`remember` (boolean, default false). Throttled 5/min per email+IP; only
failed attempts count; the counter clears on success.

1. `Auth::validate` checks the credentials without signing in.
2. On success, `Auth::login` signs the user in (remember-me when asked) and
   `Redirect::intended` sends them to the page they tried to visit, falling
   back to `/dashboard`.
3. Unverified users CAN log in (S2-D11). Verification is enforced by
   `RequireVerifiedEmail` on every authed page, not by the login handler:
   an unverified user who signs in lands on the verify notice page, and the
   verification link in their email then works because they are signed in.

## Invitation issue (POST /admin/invitations)

Input: `email` (required, email, lowercased), `role` (required, one of the
old app's role names), `matter_id` (optional uuid; stored, not yet enforced
because matters do not exist in the rewrite).

1. The caller must be an org admin of the org the invite targets. The org
   is always the caller's own org; cross-org creation is impossible by
   construction.
2. The System organization can never be an invite target.
3. A 32-byte random token is generated; only its SHA-256 hex is stored.
   Expiry is `now + 7 days`.
4. An `InvitationMail` is queued to the invitee with the accept URL. The
   accept URL is also flashed to the session exactly once for the admin.
   The plaintext token is never logged and never persisted.

## Invitation accept (GET/POST /invitations/{token})

- GET: a valid token shows the invite (email, role, org name, expiry) and
  the registration form prefilled with the invitee email, plus, for a
  signed-in user whose email matches, an "Accept invitation" button.
  Any invalid state returns an identical 404.
- POST `/accept`: the signed-in user's email must match the invitee email;
  otherwise a generic `invitation_invalid` error and no detail. On success
  the invitation is marked accepted and the user is sent to `/dashboard`.

## Console: first-admin bootstrap

`vision-systems setup:admin --email ian.b@justicequest.pro --name "Ian Bruce" --org "Justice Quest"`:

1. Creates the first organization (slug `justice-quest`) if none exists.
   Refuses to create a second org; the command is for bootstrap only.
2. Creates the admin user (role `org_admin`, `email_verified_at = now`)
   if the email has no account; if the account already exists, it does not
   duplicate it.
3. The initial password comes from the `VISION_SETUP_PASSWORD` environment
   variable when present (read once, never echoed, never stored). When it
   is absent, the account is created with a random password nobody knows,
   and the command prints a one-time password-reset URL to the terminal
   where it runs (single-use, 60 minutes). That URL is the first-login
   path: Ian opens it, sets his own password, and signs in at `/login`.
   The reset URL is never written to a file, a log, or the repo.

## Page props

- `auth/Login`, `auth/Register`, `auth/ForgotPassword`,
  `auth/ResetPassword`, `auth/VerifyEmail`: form pages; errors come from
  validation as usual; `status` flash messages are shared by the Inertia
  middleware.
- `Invitations/Show`: `email`, `role`, `organizationName`, `expiresAt`,
  `token` (the holder already has it via the URL), `isSignedInAsInvitee`.
- `admin/Invitations`: `invitations` (id, email, role, matter title or
  null, status, expires_at, created_at; never a token hash),
  `roleOptions`, `orgName`, plus the one-time `invitationAcceptUrl` flash
  when present.
- `Dashboard`: `name`, `email`, `organizationName`, `role`.
- Shared props (all pages): the authenticated user (`id`, `name`, `email`,
  `organizationName`, `role`) or null; `status` flash.

## Authorization

- Org admin check is a policy on `Invitation`: `user.role == "org_admin"`
  and the invitation's `org_id` equals the user's `org_id`. Non-admins get
  a 404 on admin routes (no existence leak), enforced by the policy, not by
  hiding links.
- Invitation rows are always scoped to the caller's org in every query.
- `RequireVerifiedEmail` gates `/dashboard` and any later authed surface.

## Mail

- `InvitationMail`: subject "You are invited to Vision Systems"; view
  `resources/views/mail/invitation.html`; receives the invitee email, org
  name, role, accept URL, and expiry. Queued.
- Built-in `ResetPasswordEmail` and `VerificationEmail` are used as
  shipped; their views may be copied under `resources/views/vendor/laravel/`
  later for branding, not in this spike.
