use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").length(100).unique();
            table.jsonb("settings").default("{}");
            table.timestamps();
        })
        .await?;

    // The System organization owns audit events no real organization can be
    // attributed to. It is never listed and never assignable to users or
    // invitations.
    db::query!(
        "INSERT INTO organizations (id, name, slug, created_at, updated_at) \
         VALUES ('00000000-0000-0000-0000-000000000000', 'System', 'system', NOW(), NOW()) \
         ON CONFLICT (id) DO NOTHING"
    )
    .insert()
    .await?;

    Ok(())
}
