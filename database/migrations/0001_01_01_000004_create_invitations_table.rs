use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations").cascade_on_delete();
            table.string("email");
            table.string("token_hash").unique();
            table.string("role").length(50);
            table.uuid("matter_id").nullable();
            table.foreign_id("invited_by").references("users").cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("created_at");

            table.index(["org_id", "email"]);
        })
        .await
}
