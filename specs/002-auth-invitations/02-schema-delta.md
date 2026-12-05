# 002 - Auth and Invite-Only Registration - Schema delta

Forward-only migrations. Nothing landed in S1 is edited.

## 0001_01_01_000003_create_organizations_table

`organizations`, same shape as the old app:

| Column | Type | Notes |
|---|---|---|
| `id` | uuid, primary | Generated (v7) on create |
| `name` | string | |
| `slug` | string(100), unique | |
| `settings` | jsonb, default `{}` | Typed JSON column |
| `created_at`, `updated_at` | timestamps | |

Seed row in the same migration: the System organization, id
`00000000-0000-0000-0000-000000000000`, name `System`, slug `system`.
It owns audit events no real org can be attributed to (login failures for
unknown emails). It is never listed and never assignable to users, and
invitations can never target it.

## 0001_01_01_000004_create_invitations_table

`invitations`, same shape as the old app (`created_at` only, no
`updated_at`):

| Column | Type | Notes |
|---|---|---|
| `id` | uuid, primary | Generated (v7) on create |
| `org_id` | uuid, FK `organizations` | The inviting org |
| `email` | string | Lowercased on write; the invitee email |
| `token_hash` | string, unique | SHA-256 hex of the plaintext token; the plaintext is never stored |
| `role` | string(50) | One of the old app's role names |
| `matter_id` | uuid, nullable | Matter scope; no FK yet (no matters table in the rewrite). Unwired until matters exist. |
| `invited_by` | bigint, FK `users` | The admin who issued the invite |
| `expires_at` | timestamp | `now + 7 days` at issue |
| `accepted_at` | timestamp, nullable | Set on accept; a set value means single-use is spent |
| `revoked_at` | timestamp, nullable | Set on revoke; accepted invitations cannot be revoked |
| `created_at` | timestamp | |

Index on `(org_id, email)`.

## 0001_01_01_000005_add_org_and_role_to_users

| Column | Type | Notes |
|---|---|---|
| `org_id` | uuid, nullable, FK `organizations` | One org per user (014-D02). Nullable only because the scaffold's existing rows have none; every user created through registration or setup has one. |
| `role` | string(50), nullable | One of the old app's role names. The admin check is `role == "org_admin"` within the user's org. |

No change to the `sessions` table (the scaffold already creates it) and no
change to the `users` primary key (still the scaffold's auto-incrementing
`u64`; the full UUID schema port is S7's job).
