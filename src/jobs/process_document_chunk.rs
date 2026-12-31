use laravel::queue::{Queueable, job};
use laravel::str::Uuid;

use crate::services::documents;

/// Process an inclusive 1-based page range (default 15 pages) in one OCR
/// request to preserve `section_hierarchy` and keep 100s-of-pages PDFs fast.
/// Falls back to individual pages on chunk error so a bad page fails alone.
#[derive(Queueable)]
pub struct ProcessDocumentChunk {
    pub document_id: Uuid,
    pub page_start: i32,
    pub page_end: i32,
    pub force: bool,
}

#[job(tries = 3)]
impl ProcessDocumentChunk {
    pub async fn handle(self) -> laravel::Result<()> {
        documents::process_range(self.document_id, self.page_start, self.page_end, self.force).await
    }
}
