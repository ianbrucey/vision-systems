use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{Matter, Organization, User};

/// One uploaded file, stored unchanged (004-D06). A file and a document
/// are separate records: a document is a page range in a file (004-D08).
#[model(table = "files")]
pub struct StoredFile {
    pub id: Uuid,
    pub org_id: Uuid,
    pub matter_id: Uuid,
    pub original_name: String,
    pub stored_path: String,
    pub sha256: String,
    pub byte_size: i64,
    pub page_count: Option<i32>,
    pub uploaded_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "matter_id")]
    pub matter: BelongsTo<Matter>,
    #[belongs_to(foreign_key = "uploaded_by")]
    pub uploader: BelongsTo<User>,
    #[has_many(foreign_key = "file_id")]
    pub documents: HasMany<Document>,
}

#[model]
pub struct Document {
    pub id: Uuid,
    pub org_id: Uuid,
    pub matter_id: Uuid,
    pub file_id: Uuid,
    pub title: String,
    pub page_start: i32,
    pub page_end: i32,
    pub kind: Option<String>,
    #[default]
    pub classification: String,
    pub archived_at: Option<Timestamp>,
    pub archived_by: Option<u64>,
    pub archive_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "org_id")]
    pub organization: BelongsTo<Organization>,
    #[belongs_to(foreign_key = "matter_id")]
    pub matter: BelongsTo<Matter>,
    #[belongs_to(foreign_key = "file_id")]
    pub file: BelongsTo<StoredFile>,
    #[has_many]
    pub pages: HasMany<DocumentPage>,
    #[has_many]
    pub sections: HasMany<Section>,
}

/// A structural section in a document's table of contents, populated from
/// DataLab's `section_hierarchy` / `SectionHeader` blocks or fixture headings.
#[model]
pub struct Section {
    pub id: Uuid,
    pub org_id: Uuid,
    pub matter_id: Uuid,
    pub document_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub external_ref: Option<String>,
    #[default]
    pub heading_level: i32,
    pub title: String,
    pub page_start: i32,
    pub page_end: Option<i32>,
    #[default]
    pub block_count: i32,
    #[default]
    pub heading_chain: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "document_id")]
    pub document: BelongsTo<Document>,
}

#[model]
pub struct DocumentPage {
    pub id: Uuid,
    pub org_id: Uuid,
    pub matter_id: Uuid,
    pub file_id: Uuid,
    pub document_id: Uuid,
    pub page_number: i32,
    #[default]
    pub status: String,
    pub failure_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "document_id")]
    pub document: BelongsTo<Document>,
    #[has_many(foreign_key = "document_page_id")]
    pub text_units: HasMany<TextUnit>,
}

/// One provider read of one page. A re-read is a new run; old runs and
/// their units are never rewritten, so old citations keep their meaning.
#[model]
pub struct OcrRun {
    pub id: Uuid,
    pub document_page_id: Uuid,
    pub provider: String,
    pub mode: String,
    pub raw_response: Option<Value>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "document_page_id")]
    pub page: BelongsTo<DocumentPage>,
}

/// A paragraph or item of extracted text with its provenance: page,
/// position box, confidence, section ancestry, raw HTML, and the run
/// that produced it (004 C8 + v2 foundation upgrade).
#[model]
pub struct TextUnit {
    pub id: Uuid,
    pub org_id: Uuid,
    pub matter_id: Uuid,
    pub document_id: Uuid,
    pub document_page_id: Uuid,
    pub ocr_run_id: Uuid,
    pub section_id: Option<Uuid>,
    pub sequence: i32,
    #[default]
    pub kind: String,
    pub text: String,
    pub html_content: Option<String>,
    pub external_ref: Option<String>,
    pub corrected_text: Option<String>,
    pub bbox: Value,
    pub confidence: Option<f64>,
    #[default]
    pub needs_check: bool,
    pub cross_page_group: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "document_page_id")]
    pub page: BelongsTo<DocumentPage>,
    #[belongs_to(foreign_key = "ocr_run_id")]
    pub run: BelongsTo<OcrRun>,
}

impl TextUnit {
    /// What a reader sees and what search matches: the correction when
    /// one exists, beside the original which always stays visible.
    pub fn effective_text(&self) -> &str {
        self.corrected_text.as_deref().unwrap_or(&self.text)
    }
}

#[factory(StoredFile)]
pub struct StoredFileFactory;

impl StoredFileFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<StoredFile> {
        create!(StoredFile {
            organization: Organization::factory(),
            matter: Matter::factory(),
            uploader: User::factory(),
            original_name: "letter.pdf".to_string(),
            stored_path: "files/letter.pdf".to_string(),
            sha256: "0".repeat(64),
            byte_size: 1024,
        })
    }
}

#[factory(Document)]
pub struct DocumentFactory;

impl DocumentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Document> {
        create!(Document {
            organization: Organization::factory(),
            matter: Matter::factory(),
            file: StoredFile::factory(),
            title: "Letter".to_string(),
            page_start: 1,
            page_end: 1,
        })
    }
}
