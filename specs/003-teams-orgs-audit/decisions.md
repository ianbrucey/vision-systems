# 003 - Teams, Organizations, Policies, Audit - Decisions

| Date | ID | Decision | Status |
|---|---|---|---|
| 2026-12-07 | S3-D01 | **Teams mirror the old app exactly**: name + org + members via `team_user`, no team roles, no team hierarchy, no team settings. | [D] |
| 2026-12-07 | S3-D02 | **One org per user stands** (014-D02, formally [O] but the standing rule). Nothing in S3 assumes multi-org. | [D] |
| 2026-12-07 | S3-D03 | **Roles/permissions rules are ported as a capability map** (Rust constant mirroring the old app's `PermissionMatrixSeeder::MATRIX`), checked through policies. The Spatie-style roles/permissions tables are deferred to S7 (full schema port). | [D] |
| 2026-12-07 | S3-D04 | **Matter grants and document grants tables are deferred to S7**: no matters or documents tables exist in the rewrite yet, so their foreign keys would dangle. The policy layer is shaped so grants plug in at S7. | [D] |
| 2026-12-07 | S3-D05 | **Audit shape mirrors the old app**: hash-chained rows, per-org advisory lock, privileged-key payload blocklist, append-only trigger plus model guards plus REVOKE. Divergences recorded in the schema delta: `actor_id` is u64 (S2-D10), `ip` is text (no `inet` type in the Rust schema builder). | [D] |
| 2026-12-07 | S3-D06 | **`AuditLogger` is the sole writer of `audit_events`.** Application code never inserts into the table directly; an architecture test enforces it. | [D] |
| 2026-12-07 | S3-D07 | **Denials on the new surfaces are audited at the handler**: the handler checks `can` first, logs the denial event, then returns 404. The policy stays the single source of truth for the decision. | [D] |
| 2026-12-07 | S3-D08 | **`audit_events.matter_id` has no foreign key until S7**, the same as `invitations.matter_id` in S2. | [D] |
| 2026-12-07 | S3-D09 | **No new organization CRUD in S3.** Organizations are created by `setup:admin` only; the admin surface lists teams and the audit log, not org settings. | [D] |
| 2026-12-07 | S3-D10 | **The audit log page is org-admin only** (`org.audit.view` capability). Payloads are shown to the org admin in the row detail. | [D] |
| 2026-12-07 | S3-D11 | **Audit events are written by direct logger calls, not framework events.** The framework's event/listener system is noted for future notification fan-out but is not the audit path; the logger call is explicit and synchronous with the action it records. | [D] |
| 2026-12-07 | S3-D12 | **Fixtures follow the S2 precedent**: no separate `04-fixtures.json`; the canonical scenario is implemented by test helpers in `tests/teams.rs`, `tests/audit_logger.rs`, `tests/audit_events.rs`, and `tests/audit_wiring.rs`, and documented in the brief. | [D] |
| 2026-12-07 | S3-D13 | **`team_user.created_at` has a DB default (`now()` via `.use_current()`)**: the framework's `attach` inserts only the two join keys, so the column must default itself. The old app's column shape is preserved. | [D] |
| 2026-12-07 | S3-D14 | **Invitation destroy denial is audited as `invitation.delete.denied`**: the contract's wiring table gains the event (list denial stays `invitation.view.denied`). Every policy denial on the new surfaces has its own event name. | [D] |
| 2026-12-07 | S3-D15 | **Route-model binding resolves by model name, not handler parameter name**: the remove-member segment is `{user}` (the model), so the signed-in user parameter in that handler is named `admin` to avoid the collision. | [D] |
