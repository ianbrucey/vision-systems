use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("files", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_uuid("matter_id").references("matters");
            table.string("original_name");
            table.string("stored_path");
            table.string("sha256").length(64);
            table.big_integer("byte_size");
            table.integer("page_count").nullable();
            table.foreign_id("uploaded_by").references("users");
            table.timestamps();

            table.unique(["matter_id", "sha256"]);
            table.index(["matter_id", "created_at", "id"]);
        })
        .await?;

    tx.schema()
        .create("documents", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_uuid("matter_id").references("matters");
            table.foreign_uuid("file_id").references("files");
            table.string("title");
            table.integer("page_start");
            table.integer("page_end");
            table.string("kind").nullable();
            table.string("classification").default("confidential");
            table.timestamps();

            table.index(["matter_id", "created_at", "id"]);
        })
        .await
}
