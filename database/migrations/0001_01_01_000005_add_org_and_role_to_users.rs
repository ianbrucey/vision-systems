use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.foreign_uuid("org_id").nullable().references("organizations").null_on_delete();
            table.string("role").length(50).nullable();
        })
        .await
}
