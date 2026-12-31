use laravel::console::{Console, command};

use crate::models::Document;
use crate::services::documents;

/// Re-normalize all active documents from their stored `ocr_runs.raw_response`
/// payloads without re-calling or re-paying OCR.
#[command("documents:renormalize")]
pub async fn renormalize_documents(console: &mut Console) -> laravel::Result<()> {
    let docs: Vec<Document> = Document::query()
        .order_by(Document::created_at)
        .get()
        .await?
        .into_iter()
        .filter(|d| d.archived_at.is_none())
        .collect();
    if docs.is_empty() {
        console.info("No active documents found.");
        return Ok(());
    }
    for doc in docs {
        let count = documents::renormalize_document(doc.id).await?;
        console.success(format!(
            "Re-normalized “{}” ({count} pages rebuilt from stored raw JSON).",
            doc.title
        ));
    }
    Ok(())
}
