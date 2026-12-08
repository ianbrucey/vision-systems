# 003 - Teams, Organizations, Policies, Audit - Schema delta

Forward-only migrations. Nothing landed in S1/S2 is edited.

## 0001_01_01_000006_create_teams_tables

`teams` and `team_user`, same shape as the old app:

### `teams`

| Column | Type | Notes |
|---|---|---|
| `id` | uuid, primary | Generated (v7) on create |
| `org_id` | uuid, FK `organizations` | The owning org; cascade on delete is NOT set (an org is never deleted through the app; the FK prevents orphaned teams) |
| `name` | string(255) | |
| `created_at`, `updated_at` | timestamps | |

Unique index on `(org_id, name)`.

### `team_user`

| Column | Type | Notes |
|---|---|---|
| `team_id` | uuid, FK `teams`, cascade on delete | |
| `user_id` | bigint, FK `users`, cascade on delete | Users keep the scaffold's u64 id (S2-D10) |
| `created_at` | timestamp, DB default `now()` (`.use_current()`) | Membership only; no role on the pivot. The default exists because the framework's `attach` inserts only the two keys. |

Composite primary key `(team_id, user_id)`. Index on `user_id`.

## 0001_01_01_000007_create_audit_events_table

`audit_events`, same shape as the old app, with two recorded divergences:

| Column | Type | Notes |
|---|---|---|
| `id` | uuid, primary | Generated (v7) on create |
| `org_id` | uuid, FK `organizations` | The tenant the event belongs to; System org id for unattributable events |
| `actor_id` | bigint, nullable, FK `users` | The acting user, or null (e.g. failed login for an unknown email). DIVERGENCE: the old app uses a UUID FK; the rewrite keeps u64 user ids until S7 (S2-D10) |
| `event` | string(100) | Dotted name, e.g. `team.created`, `auth.login.failed` |
| `auditable_type` | string, nullable | Model class name the event is about, e.g. `Team` |
| `auditable_id` | uuid, nullable | Id of the auditable record, when it has a UUID id |
| `matter_id` | uuid, nullable | Matter scope; NO foreign key yet (no matters table in the rewrite), same as `invitations.matter_id` in S2. The FK is added in S7. |
| `ip` | string, nullable | DIVERGENCE: the old app uses Postgres `inet`; the Rust schema builder has no `inet` type, so the client IP is stored as text |
| `user_agent` | text, nullable | |
| `payload` | jsonb, default `{}` | Event details; never contains privileged keys (enforced by the logger) |
| `prev_hash` | char(64) | Previous `row_hash` for the org, or 64 zeros for the genesis row |
| `row_hash` | char(64) | `sha256(prev_hash \| event \| actor_id \| created_at ISO-8601 \| canonical JSON payload)` |
| `created_at` | timestamp | No `updated_at`: the table is append-only |

Indexes: `(org_id, created_at)`, `(org_id, event)`, `(matter_id, created_at)`,
`actor_id`.

### Append-only enforcement (raw SQL in the same migration)

1. `REVOKE UPDATE, DELETE ON audit_events FROM <app role>` — recorded
   for parity with the old app; it is owner-ineffective in Postgres (the
   migrator/app role owns the table), so it is defense in depth only.
2. `prevent_audit_mutation()` plpgsql function + `BEFORE UPDATE OR DELETE`
   trigger `trg_audit_no_update` raising `audit_events is append-only` —
   the genuine enforcement, identical to the old app's `001-D11` trigger.
3. The Rust model adds updating/deleting guards that throw before reaching
   the database (same as the old app's model `booted()` guards).

## Deferred to S7 (full schema port)

- `roles`, `permissions`, `model_has_roles`, `model_has_permissions`,
  `role_has_permissions` (Spatie-style, org-scoped roles) — S3-D03.
- `matter_grants` (org, matter, user-or-team subject, role, expires_at,
  granted_by; partial uniques; exactly-one-subject check) — S3-D04.
- `document_grants` (document, user, level viewer/commenter/editor,
  created_by; unique per document+user) — S3-D04.
- Foreign key on `audit_events.matter_id` — S3-D08.
- Foreign key on `invitations.matter_id` — already deferred in S2 (S2-D09).
- Full UUID port of `users.id` — S2-D10.

## Tenant keys

- `teams.org_id`, `team_user` via its team, `audit_events.org_id`.
  Every query on these tables is scoped by the caller's `org_id` in the
  handler or policy; there is no unscoped repository path.
