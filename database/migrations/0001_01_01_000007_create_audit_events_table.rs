use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_events", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_id("actor_id").nullable().references("users");
            table.string("event").length(100);
            table.string("auditable_type").nullable();
            table.uuid("auditable_id").nullable();
            table.uuid("matter_id").nullable();
            table.string("ip").nullable();
            table.text("user_agent").nullable();
            table.jsonb("payload").default("{}");
            table.char("prev_hash").length(64);
            table.char("row_hash").length(64);
            table.timestamp("created_at");

            table.index(["org_id", "created_at"]);
            table.index(["org_id", "event"]);
            table.index(["matter_id", "created_at"]);
            table.index(["actor_id"]);
        })
        .await?;

    // 001-D04: append-only enforcement at the DB level. REVOKE is
    // owner-ineffective in Postgres (the migrator/app role owns the table),
    // so it is defense in depth only; the trigger below is the genuine
    // enforcement. The role is resolved at runtime so the migration works
    // on any connection (local test role, staging role).
    db::query!(
        "DO $$ BEGIN
             EXECUTE 'REVOKE UPDATE, DELETE ON audit_events FROM ' || quote_ident(current_user);
         END $$"
    )
    .statement()
    .await?;

    // 001-D11: a BEFORE UPDATE/DELETE trigger fires for the owner too,
    // giving genuine DB-level append-only enforcement.
    db::query!(
        "CREATE OR REPLACE FUNCTION prevent_audit_mutation() RETURNS trigger
         LANGUAGE plpgsql AS $$
         BEGIN
             RAISE EXCEPTION 'audit_events is append-only';
         END;
         $$"
    )
    .statement()
    .await?;
    db::query!("DROP TRIGGER IF EXISTS trg_audit_no_update ON audit_events")
        .statement()
        .await?;
    db::query!(
        "CREATE TRIGGER trg_audit_no_update
         BEFORE UPDATE OR DELETE ON audit_events
         FOR EACH ROW EXECUTE FUNCTION prevent_audit_mutation()"
    )
    .statement()
    .await?;

    Ok(())
}
