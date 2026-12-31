use laravel::model::update;
use laravel::queue::{Queueable, job};
use laravel::storage;
use laravel::str::Uuid;

use crate::models::{Document, DocumentPage, StoredFile};
use crate::services::intake::{self, FileKind};
use crate::services::mistral::{AudioProvider, VisionProvider};
use crate::services::ocr::Provider as OcrProvider;

/// Async processor for media files:
/// - **Audio/Video:** transcribes via Mistral `voxtral-mini-latest` (when
///   `AUDIO_PROVIDER=mistral` and `MISTRAL_API_KEY` are set) or fixture mode.
/// - **Images:** runs DataLab OCR (when `OCR_PROVIDER=datalab`), falling back
///   to Mistral `pixtral-large-latest` visual description when OCR returns
///   zero blocks — matching `/Users/ianbruce/code/vision`.
#[derive(Queueable)]
pub struct ProcessMediaDocument {
    pub document_id: Uuid,
    pub page_id: Uuid,
}

#[job(tries = 3)]
impl ProcessMediaDocument {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(document) = Document::find(self.document_id).await? else {
            return Ok(());
        };
        let Some(mut page) = DocumentPage::find(self.page_id).await? else {
            return Ok(());
        };
        let file = StoredFile::find_or_fail(document.file_id).await?;
        let bytes = storage::get_with_limit(&file.stored_path, 128 * 1024 * 1024).await?;
        let kind = FileKind::from_filename(&file.original_name);

        update!(page {
            status: "processing".to_string(),
            failure_reason: None::<String>
        })
        .await?;

        match kind {
            FileKind::Audio => {
                let provider = AudioProvider::from_env();
                match provider.transcribe(&bytes, &file.original_name).await {
                    Ok(Some(tr)) => {
                        intake::persist_non_pdf(&document, &mut page, provider.name(), tr.blocks, &file.original_name)
                            .await?;
                    }
                    Ok(None) => {
                        update!(page {
                            status: "stored".to_string()
                        })
                        .await?;
                    }
                    Err(reason) => {
                        update!(page {
                            status: "failed".to_string(),
                            failure_reason: Some(reason),
                        })
                        .await?;
                    }
                }
            }
            FileKind::Image => {
                let ocr = OcrProvider::from_env();
                let mut blocks = Vec::new();
                let mut provider_name = ocr.name();

                if matches!(ocr, OcrProvider::Datalab { .. })
                    && let Ok(res) = ocr.read_page(&bytes, 1).await
                {
                    blocks = res
                        .units
                        .into_iter()
                        .map(|u| {
                            let heading_level = (u.kind == "heading").then_some(1);
                            intake::ExtractedBlock {
                                kind: u.kind,
                                heading_level,
                                text: u.text,
                                html_content: u.html_content,
                            }
                        })
                        .collect();
                }

                // Fallback to Mistral vision when OCR returns no text blocks (matches vision).
                if blocks.is_empty() {
                    let vision = VisionProvider::from_env();
                    match vision.describe(&bytes, &file.original_name).await {
                        Ok(Some(block)) => {
                            provider_name = vision.name();
                            blocks.push(block);
                        }
                        Ok(None) => {
                            update!(page {
                                status: "stored".to_string()
                            })
                            .await?;
                            return Ok(());
                        }
                        Err(reason) => {
                            update!(page {
                                status: "failed".to_string(),
                                failure_reason: Some(reason),
                            })
                            .await?;
                            return Ok(());
                        }
                    }
                }

                intake::persist_non_pdf(&document, &mut page, provider_name, blocks, &file.original_name).await?;
            }
            _ => {
                update!(page {
                    status: "stored".to_string()
                })
                .await?;
            }
        }
        Ok(())
    }
}
