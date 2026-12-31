use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 1. Soft-delete / intake archive columns on documents (audit-logged).
    db::query!(
        "ALTER TABLE documents
         ADD COLUMN IF NOT EXISTS archived_at TIMESTAMPTZ NULL,
         ADD COLUMN IF NOT EXISTS archived_by BIGINT NULL REFERENCES users(id),
         ADD COLUMN IF NOT EXISTS archive_reason TEXT NULL"
    )
    .statement()
    .await?;
    db::query!(
        "CREATE INDEX IF NOT EXISTS idx_documents_matter_archived
         ON documents (matter_id, archived_at)"
    )
    .statement()
    .await?;

    // 2. Hierarchical table-of-contents sections per document.
    tx.schema()
        .create("sections", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("org_id").references("organizations");
            table.foreign_uuid("matter_id").references("matters");
            table.foreign_uuid("document_id").references("documents");
            table.uuid("parent_id").nullable();
            table.string("external_ref").nullable();
            table.integer("heading_level").default(0);
            table.text("title");
            table.integer("page_start");
            table.integer("page_end").nullable();
            table.integer("block_count").default(0);
            table.jsonb("heading_chain").default("[]");
            table.timestamps();

            table.index(["document_id", "page_start"]);
            table.index(["matter_id"]);
        })
        .await?;

    db::query!(
        "ALTER TABLE sections
         ADD CONSTRAINT fk_sections_parent
         FOREIGN KEY (parent_id) REFERENCES sections(id)"
    )
    .statement()
    .await?;

    db::query!(
        "ALTER TABLE sections
         ADD COLUMN IF NOT EXISTS title_tsv TSVECTOR
         GENERATED ALWAYS AS (to_tsvector('english', coalesce(title, ''))) STORED"
    )
    .statement()
    .await?;
    db::query!("CREATE INDEX IF NOT EXISTS idx_sections_title_tsv ON sections USING GIN (title_tsv)")
        .statement()
        .await?;

    // 3. Enrich text_units with section link, raw HTML (tables/checkboxes),
    //    canonical external block ref, and generated Postgres FTS vector.
    db::query!(
        "ALTER TABLE text_units
         ADD COLUMN IF NOT EXISTS section_id UUID NULL REFERENCES sections(id),
         ADD COLUMN IF NOT EXISTS html_content TEXT NULL,
         ADD COLUMN IF NOT EXISTS external_ref TEXT NULL"
    )
    .statement()
    .await?;
    db::query!(
        "ALTER TABLE text_units
         ADD COLUMN IF NOT EXISTS text_tsv TSVECTOR
         GENERATED ALWAYS AS (
             to_tsvector('english', coalesce(corrected_text, text, ''))
         ) STORED"
    )
    .statement()
    .await?;
    db::query!("CREATE INDEX IF NOT EXISTS idx_text_units_section ON text_units (section_id)")
        .statement()
        .await?;
    db::query!("CREATE INDEX IF NOT EXISTS idx_text_units_tsv ON text_units USING GIN (text_tsv)")
        .statement()
        .await?;
    db::query!(
        "CREATE INDEX IF NOT EXISTS idx_text_units_external_ref ON text_units (document_id, external_ref)"
    )
    .statement()
    .await?;

    // 4. Optional pg_trgm for fuzzy section title matching (safe if role lacks extension rights).
    db::query!(
        "DO $$ BEGIN
             CREATE EXTENSION IF NOT EXISTS pg_trgm;
             EXECUTE 'CREATE INDEX IF NOT EXISTS idx_sections_title_trgm ON sections USING GIN (title gin_trgm_ops)';
         EXCEPTION WHEN insufficient_privilege THEN
             NULL;
         END $$"
    )
    .statement()
    .await?;

    Ok(())
}
