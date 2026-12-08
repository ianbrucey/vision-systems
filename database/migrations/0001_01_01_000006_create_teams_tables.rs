use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.string("name");
            table.timestamps();

            table.unique(["org_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("team_user", |table| {
            table
                .foreign_uuid("team_id")
                .references("teams")
                .cascade_on_delete();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            // `.use_current()`: the framework's `attach` inserts only the
            // two keys, so the DB fills `created_at` itself.
            table.timestamp("created_at").use_current();

            table.primary(["team_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await
}
