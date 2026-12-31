use laravel::queue::{Queueable, job};
use laravel::str::Uuid;

use crate::services::documents;

/// One job per page (004-D04), dispatched as a batch at upload; a retry
/// dispatches a single forced job for its page only (C7).
#[derive(Queueable)]
pub struct ProcessDocumentPage {
    pub page_id: Uuid,
    pub force: bool,
}

#[job(tries = 3)]
impl ProcessDocumentPage {
    pub async fn handle(self) -> laravel::Result<()> {
        documents::process_page(self.page_id, self.force).await
    }
}
