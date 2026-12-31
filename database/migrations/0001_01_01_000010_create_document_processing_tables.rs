use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("document_pages", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_uuid("matter_id").references("matters");
            table.foreign_uuid("file_id").references("files");
            table.foreign_uuid("document_id").references("documents");
            table.integer("page_number");
            table.string("status").default("pending");
            table.text("failure_reason").nullable();
            table.timestamps();

            table.unique(["document_id", "page_number"]);
            table.index(["document_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("ocr_runs", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("document_page_id").references("document_pages");
            table.string("provider");
            table.string("mode");
            table.jsonb("raw_response").nullable();
            table.timestamp("created_at").use_current();

            table.index(["document_page_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("text_units", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_uuid("matter_id").references("matters");
            table.foreign_uuid("document_id").references("documents");
            table.foreign_uuid("document_page_id").references("document_pages");
            table.foreign_uuid("ocr_run_id").references("ocr_runs");
            table.integer("sequence");
            table.string("kind").default("paragraph");
            table.text("text");
            table.text("corrected_text").nullable();
            table.jsonb("bbox");
            table.double("confidence").nullable();
            table.boolean("needs_check").default(false);
            table.uuid("cross_page_group").nullable();
            table.timestamps();

            table.index(["document_page_id", "sequence"]);
            table.index(["matter_id"]);
        })
        .await
}
