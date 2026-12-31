use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matters", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.string("title");
            table.text("description").nullable();
            table.string("lifecycle_state").default("INTAKE");
            table.string("classification").default("confidential");
            table.foreign_id("created_by").references("users");
            table.timestamps();

            table.index(["org_id", "updated_at", "id"]);
        })
        .await?;

    tx.schema()
        .create("matter_grants", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("matter_id")
                .references("matters")
                .cascade_on_delete();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            table.foreign_id("granted_by").references("users");
            // The framework's `attach` inserts only the keys, so the DB
            // fills `created_at` itself (same pattern as `team_user`).
            table.timestamp("created_at").use_current();

            table.unique(["matter_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await
}
