# 003 - Teams, Organizations, Policies, Audit - Contract

## Services

### Capabilities (`src/services/capabilities.rs`)

A Rust constant mirroring the old app's `PermissionMatrixSeeder::MATRIX`.
It is the rulebook for org-level capabilities; policies check it, and the
Spatie-style tables are deferred to S7 (S3-D03).

| Capability | Meaning | Roles holding it (old MATRIX) |
|---|---|---|
| `org.users.manage` | Manage org users/roles/teams/invitations | `org_admin` |
| `org.audit.view` | View the org audit log | `org_admin` |
| `org.matters.create` | Create a matter | `org_admin`, `attorney` |
| `org.directory.view` | List the org user directory | `org_admin`, `attorney`, `paralegal`, `viewer` |
| `org.templates.publish` | Publish document templates | `template_editor` |
| `org.holds.manage` | Place and release legal holds | `legal_hold` |

```rust
pub fn role_has_capability(role: &str, capability: &str) -> bool;
pub fn user_has_capability(user: &User, capability: &str) -> bool; // via user.role
```

`outside_counsel` holds no org-level capability (default-deny, matter
access only via explicit grants, which do not exist yet in the rewrite).

### AuditLogger (`src/services/audit_logger.rs`)

The sole writer of `audit_events` (S3-D06). An architecture test fails
the build if any other file inserts into the table.

```rust
pub struct AuditLogger;

impl AuditLogger {
    /// Writes one event. `actor` is None for unattributable events
    /// (failed login for an unknown email); the org then resolves to the
    /// explicit org id, the actor's org, or the System org, in that order.
    /// `matter_id` is None until matters exist. Returns the stored row.
    /// Rejects payloads containing privileged keys.
    pub async fn log(
        event: &str,
        actor: Option<&User>,
        payload: serde_json::Value,
        matter_id: Option<Uuid>,
        explicit_org_id: Option<Uuid>,
    ) -> laravel::Result<AuditEvent>;
}
```

Algorithm (mirrors the old app):

1. Reject the payload when any key at any nesting depth contains,
   case-insensitively, `password`, `secret`, `token`, `hash`, or
   `recovery`. The offending value is never included in the error.
   The check happens before any database work.
2. Resolve `org_id`: explicit org id, else the actor's `org_id`, else
   the System org id. A call with no resolvable org is a programmer
   error and fails.
3. Inside one transaction, take the per-org advisory lock
   (`SELECT pg_advisory_xact_lock(hashtext($org_id))`) so concurrent
   writers cannot fork the chain.
4. `prev_hash` is the latest `row_hash` for the org, or 64 zeros for
   the genesis row.
5. `row_hash = sha256(prev_hash | event | actor_id | created_at ISO-8601
   | canonical JSON payload)`, where canonical JSON sorts keys
   recursively, uses no whitespace, and never escapes slashes or
   unicode. `created_at` is truncated to microseconds before hashing and
   inserting: Postgres `timestamptz` stores microseconds, so the hashed
   value must equal the stored value or the chain could never be
   re-verified from stored rows.
6. Insert the row with `created_at = now()`. No update or delete path
   exists.

The logger takes the client IP and user agent from the payload when the
caller supplies them (`ip`, `user_agent` keys); those two keys are exempt
from the blocklist only as top-level transport fields, never nested.

## Routes

All web routes. New routes sit inside the existing `Authenticate` +
`RequireVerifiedEmail` group; the admin group adds the org-admin policy
checks below.

| Method and path | Handler | Auth | Purpose |
|---|---|---|---|
| GET `/admin/teams` | `admin::teams::index` | Verified, org admin (`org.users.manage`) | List the org's teams with member counts |
| POST `/admin/teams` | `admin::teams::store` | Verified, org admin | Create a team in the caller's org |
| GET `/admin/teams/{team}` | `admin::teams::show` | Verified, org admin | Team detail: members, add-member form (org users), rename, delete |
| PATCH `/admin/teams/{team}` | `admin::teams::update` | Verified, org admin | Rename the team |
| DELETE `/admin/teams/{team}` | `admin::teams::destroy` | Verified, org admin | Delete the team and its memberships |
| POST `/admin/teams/{team}/members` | `admin::teams::add_member` | Verified, org admin | Add one org user to the team |
| DELETE `/admin/teams/{team}/members/{user}` | `admin::teams::remove_member` | Verified, org admin | Remove one member from the team |
| GET `/admin/audit-events` | `admin::audit_events::index` | Verified, org admin (`org.audit.view`) | List the org's audit events, newest first, filterable by event and actor |

## Team operations

### Create (POST /admin/teams)

Input: `name` (required, max 255, trimmed).

1. The caller must hold `org.users.manage` in their own org (policy
   `TeamPolicy::create`). Otherwise the denial is audited as
   `team.manage.denied` and the response is 404.
2. The org is always the caller's own org; the System org can never be
   a team target.
3. The name must be unique within the org; a duplicate fails validation
   on `name` ("A team with this name already exists in your
   organization.").
4. On success the team is created and `team.created` is audited with
   payload `{team_id, team_name}`. Redirect back with status
   "Team created."

### Rename (PATCH /admin/teams/{team})

Input: `name` (required, max 255, trimmed).

1. The team is loaded by id. A missing team is a 404. A team of another
   org fails the policy (`TeamPolicy::update`), is audited as
   `team.manage.denied`, and returns 404.
2. The new name must be unique within the org (excluding this team).
3. On success `team.updated` is audited with payload
   `{team_id, old_name, new_name}`.

### Delete (DELETE /admin/teams/{team})

1. Same load and policy as rename (`TeamPolicy::delete`).
2. Membership rows are removed with the team (cascade on delete).
3. On success `team.deleted` is audited with payload
   `{team_id, team_name}`. Redirect to `/admin/teams` with status
   "Team deleted."

### Add member (POST /admin/teams/{team}/members)

Input: `user_id` (required, u64, must exist).

1. Same load and policy as rename (`TeamPolicy::update_members`).
2. The user must belong to the caller's org; a user of another org, or
   a user with no org, fails validation on `user_id` ("That user is not
   in your organization."). The System org has no users, so this also
   covers it.
3. Adding a user who is already a member is a no-op success (idempotent):
   no duplicate row, no error, no second audit event.
4. On a new membership `team.membership.added` is audited with payload
   `{team_id, team_name, user_id, user_email}`.

### Remove member (DELETE /admin/teams/{team}/members/{user})

1. Same load and policy as rename (`TeamPolicy::update_members`).
2. Removing a user who is not a member is a no-op success (idempotent).
3. On a removed membership `team.membership.removed` is audited with
   payload `{team_id, team_name, user_id, user_email}`.

## Audit log (GET /admin/audit-events)

Input (query): `event` (optional, exact event name), `actor` (optional,
user id), `page` (optional, default 1).

1. The caller must hold `org.audit.view` (policy
   `AuditEventPolicy::view_any`). Otherwise the denial is audited as
   `audit.view.denied` and the response is 404.
2. Events are scoped to the caller's org, newest first, 25 per page.
   The System org's events are never listed (they belong to no real
   org's admin).
3. Each row shows the event name, actor name and email (or "system"
   when `actor_id` is null), the auditable type and id when present,
   the timestamp, and the payload as JSON in a row detail. Payloads
   never contain privileged keys (enforced at write time).

## Audit wiring into existing flows

These calls are added to the S2 handlers; no flow behavior changes.

| Flow | Event on allow | Event on denial/failure |
|---|---|---|
| Login success | `auth.login` (`{email}`) | — |
| Login bad credentials | — | `auth.login.failed` (`{email}`; actor is the matched user when the email exists, else none with System org) |
| Logout | `auth.logout` | — |
| Registration via invite | `user.registered` (`{email, org_id}`) | Registration failures are validation errors, not audited |
| Password reset completed | `auth.password.reset` (`{email}`) | — |
| Email verified | `auth.email.verified` (`{email}`) | — |
| Invite created (admin) | `invitation.created` (`{invitation_id, email, role}`) | `invitation.create.denied` |
| Invite list viewed (admin) | — | `invitation.view.denied` |
| Invite revoked (admin) | `invitation.revoked` (`{invitation_id, email}`) | `invitation.delete.denied` |
| Invite accepted | `invitation.accepted` (`{invitation_id, email}`) | Bad-token lookups are 404s without an actor; not audited (no org to attribute to) |

Denial auditing pattern (S3-D07): the handler checks `user.can(...)`
first. On `false` it calls `AuditLogger::log` with the denial event and
the caller's org, then returns 404. The policy method remains the single
source of truth for the decision; the handler never re-implements the
rule.

## Authorization

- `TeamPolicy` (on `Team`, alongside the model, S2 pattern):
  `view_any`, `create`, `view`, `update`, `update_members`, `delete` —
  all require `org.users.manage` in the caller's org and, for
  record-level abilities, `team.org_id == user.org_id`. Denied as 404
  (`Access::deny_as_not_found()`), never 403.
- `AuditEventPolicy` (on `AuditEvent`): `view_any` requires
  `org.audit.view` in the caller's org. Denied as 404.
- `OrganizationPolicy` (on `Organization`): `view` requires the
  organization to be the caller's own org and not the System org. Used
  by the team and audit handlers when they load the org; there is no
  org management route in S3.
- `InvitationPolicy` is unchanged except that its handlers now audit
  denials (S3-D07).
- Every query on teams, memberships, invitations, and audit events is
  scoped by the caller's `org_id`. The System org id is excluded from
  every list.

## Page props

- `admin/Teams`: `teams` (id, name, memberCount, createdAt),
  `orgName`.
- `admin/TeamDetail`: `team` (id, name), `members` (id, name, email,
  role, joinedAt), `candidates` (org users not yet members: id, name,
  email, role), `orgName`.
- `admin/AuditEvents`: `events` (id, event, actorName, actorEmail,
  auditableType, auditableId, payload, createdAt), `filters`
  (event, actor), `eventOptions` (distinct event names in the org),
  `orgName`.
- Shared props (all pages): unchanged from S2.

## Validation errors

- Duplicate team name: `name` — "A team with this name already exists
  in your organization."
- Cross-org member add: `user_id` — "That user is not in your
  organization."
- Missing user on add: `user_id` — "That user does not exist."
- Empty team name: `name` — required / max 255, standard messages.
- All errors render on the form page as usual; no existence leak (a
  cross-org user id and a nonexistent user id produce different
  validation messages only after the caller has already passed the
  org-admin policy, so no cross-org information is disclosed to an
  unauthorized caller).

## Mail

No new mail in S3. Invitation, reset, and verification mail are
unchanged from S2.

## Data never exposed

- Audit `prev_hash` and `row_hash` are not rendered to pages (they are
  integrity internals; the chain is verified by tests, not displayed).
- The System org is never listed, never an invite target, never a team
  target.
- Team member lists show only users of the caller's org.
- Audit payloads never contain privileged keys (logger-enforced).
