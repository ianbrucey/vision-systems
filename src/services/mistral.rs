//! Mistral media processors matching `/Users/ianbruce/code/vision`:
//! - **Audio/Video transcription:** `voxtral-mini-latest` (upload -> signed URL
//!   -> transcribe -> delete remote temp file), returning timestamped blocks.
//! - **Image visual description:** `pixtral-large-latest` fallback when an
//!   image has no OCR text.
//!
//! Both stay behind explicit env gates (`AUDIO_PROVIDER=mistral`,
//! `VISION_PROVIDER=mistral`, `MISTRAL_API_KEY`) so tests and offline dev
//! send nothing off the server (004-O01).

use serde_json::{Value, json};

use crate::services::intake::ExtractedBlock;

const MISTRAL_API_BASE: &str = "https://api.mistral.ai/v1";

#[derive(Debug, Clone)]
pub struct TranscriptionResult {
    pub blocks: Vec<ExtractedBlock>,
    pub raw: Value,
}

pub enum AudioProvider {
    Disabled,
    Fixture,
    Mistral { api_key: String },
}

impl AudioProvider {
    pub fn from_env() -> Self {
        match std::env::var("AUDIO_PROVIDER").as_deref() {
            Ok("mistral") => Self::Mistral {
                api_key: std::env::var("MISTRAL_API_KEY").unwrap_or_default(),
            },
            Ok("fixture") => Self::Fixture,
            _ => Self::Disabled,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Disabled => "audio-store",
            Self::Fixture => "fixture-audio",
            Self::Mistral { .. } => "voxtral-mini",
        }
    }

    pub async fn transcribe(&self, bytes: &[u8], filename: &str) -> Result<Option<TranscriptionResult>, String> {
        match self {
            Self::Disabled => Ok(None),
            Self::Fixture => Ok(Some(fixture_transcribe(bytes, filename))),
            Self::Mistral { api_key } => mistral_transcribe(api_key, bytes, filename).await.map(Some),
        }
    }
}

pub enum VisionProvider {
    Disabled,
    Fixture,
    Mistral { api_key: String },
}

impl VisionProvider {
    pub fn from_env() -> Self {
        match std::env::var("VISION_PROVIDER").as_deref() {
            Ok("mistral") => Self::Mistral {
                api_key: std::env::var("MISTRAL_API_KEY").unwrap_or_default(),
            },
            Ok("fixture") => Self::Fixture,
            _ => Self::Disabled,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Disabled => "image-store",
            Self::Fixture => "fixture-vision",
            Self::Mistral { .. } => "pixtral-large",
        }
    }

    pub async fn describe(&self, bytes: &[u8], filename: &str) -> Result<Option<ExtractedBlock>, String> {
        match self {
            Self::Disabled => Ok(None),
            Self::Fixture => Ok(Some(ExtractedBlock {
                kind: "paragraph".to_string(),
                heading_level: None,
                text: format!("Visual description fixture for {filename}."),
                html_content: None,
            })),
            Self::Mistral { api_key } => mistral_describe_image(api_key, bytes, filename).await.map(Some),
        }
    }
}

fn fixture_transcribe(_bytes: &[u8], filename: &str) -> TranscriptionResult {
    let raw = json!({
        "provider": "fixture-audio",
        "filename": filename,
        "segments": [
            { "start": 0.0, "end": 4.2, "text": "Fixture transcript opening segment." },
            { "start": 4.2, "end": 9.8, "text": "Key admission confirmed on the record." }
        ]
    });
    let blocks = segments_to_blocks(raw["segments"].as_array().unwrap_or(&Vec::new()), "");
    TranscriptionResult { blocks, raw }
}

async fn mistral_transcribe(api_key: &str, bytes: &[u8], filename: &str) -> Result<TranscriptionResult, String> {
    if api_key.trim().is_empty() {
        return Err("MISTRAL_API_KEY is not configured.".to_string());
    }
    let bearer = format!("Bearer {}", api_key.trim());

    // 1. Upload audio file with purpose=audio.
    let upload_resp = laravel::http::client::post(format!("{MISTRAL_API_BASE}/files"))
        .header("Authorization", &bearer)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(bytes.to_vec(), filename.to_string()),
        )
        .form([("purpose", "audio")])
        .await
        .map_err(|_| "Could not upload audio to Mistral.".to_string())?;
    let upload_status = upload_resp.status().as_u16();
    let upload_body: Value = upload_resp
        .json()
        .map_err(|_| format!("Unreadable upload response from Mistral (HTTP {upload_status})."))?;
    if upload_status >= 400 {
        return Err(format!(
            "Mistral upload error ({upload_status}): {}",
            extract_mistral_error(&upload_body, upload_status)
        ));
    }
    let file_id = upload_body
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| "Mistral did not return a file id.".to_string())?
        .to_string();

    let result = async {
        // 2. Get signed URL for the uploaded audio.
        let url_resp = laravel::http::client::get(format!("{MISTRAL_API_BASE}/files/{file_id}/url"))
            .header("Authorization", &bearer)
            .await
            .map_err(|_| "Could not fetch signed audio URL from Mistral.".to_string())?;
        let url_status = url_resp.status().as_u16();
        let url_body: Value = url_resp
            .json()
            .map_err(|_| format!("Unreadable signed URL response from Mistral (HTTP {url_status})."))?;
        if url_status >= 400 {
            return Err(format!(
                "Mistral signed URL error ({url_status}): {}",
                extract_mistral_error(&url_body, url_status)
            ));
        }
        let file_url = url_body
            .get("url")
            .and_then(Value::as_str)
            .ok_or_else(|| "Mistral did not return a signed URL.".to_string())?;

        // 3. Run transcription with voxtral-mini-latest (multipart/form-data per Mistral API spec).
        let tr_resp = laravel::http::client::post(format!("{MISTRAL_API_BASE}/audio/transcriptions"))
            .header("Authorization", &bearer)
            .form([("model", "voxtral-mini-latest"), ("file_url", file_url)])
            .await
            .map_err(|_| "Mistral audio transcription request failed.".to_string())?;
        let tr_status = tr_resp.status().as_u16();
        let body: Value = tr_resp
            .json()
            .map_err(|_| format!("Unreadable transcription response from Mistral (HTTP {tr_status})."))?;
        if tr_status >= 400 {
            return Err(format!(
                "Mistral transcription error ({tr_status}): {}",
                extract_mistral_error(&body, tr_status)
            ));
        }
        let full_text = body.get("text").and_then(Value::as_str).unwrap_or_default();
        let segments = body
            .get("segments")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let blocks = segments_to_blocks(segments, full_text);
        if blocks.is_empty() {
            return Err("Mistral transcription returned empty text.".to_string());
        }
        Ok(TranscriptionResult { blocks, raw: body })
    }
    .await;

    // 4. Always best-effort delete remote temp file on Mistral.
    let _ = laravel::http::client::delete(format!("{MISTRAL_API_BASE}/files/{file_id}"))
        .header("Authorization", &bearer)
        .await;

    result
}

fn extract_mistral_error(body: &Value, code: u16) -> String {
    body.get("message")
        .and_then(Value::as_str)
        .or_else(|| body.get("detail").and_then(Value::as_str))
        .or_else(|| body.get("error").and_then(Value::as_str))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("HTTP {code}: {body}"))
}

/// Convert timestamped transcript segments (or plain full text) into blocks
/// preserving `[MM:SS]` markers and `data-start`/`data-end` attributes.
pub fn segments_to_blocks(segments: &[Value], full_text: &str) -> Vec<ExtractedBlock> {
    if !segments.is_empty() {
        let mut out = Vec::new();
        for seg in segments {
            let text = seg.get("text").and_then(Value::as_str).unwrap_or_default().trim();
            if text.is_empty() {
                continue;
            }
            let start = seg.get("start").and_then(Value::as_f64).unwrap_or(0.0);
            let end = seg.get("end").and_then(Value::as_f64).unwrap_or(start);
            let mins = (start as i64) / 60;
            let secs = (start as i64) % 60;
            let stamp = format!("[{mins:02}:{secs:02}]");
            out.push(ExtractedBlock {
                kind: "paragraph".to_string(),
                heading_level: None,
                text: format!("{stamp} {text}"),
                html_content: Some(format!(
                    r#"<p data-start="{start:.2}" data-end="{end:.2}">{stamp} {text}</p>"#
                )),
            });
        }
        return out;
    }

    let trimmed = full_text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for para in trimmed.split("\n\n") {
        let clean = para.trim();
        if clean.is_empty() {
            continue;
        }
        if clean.len() <= 500 {
            out.push(ExtractedBlock {
                kind: "paragraph".to_string(),
                heading_level: None,
                text: clean.to_string(),
                html_content: None,
            });
        } else {
            for sentence in clean.split_inclusive(['.', '!', '?']) {
                let s = sentence.trim();
                if !s.is_empty() {
                    out.push(ExtractedBlock {
                        kind: "paragraph".to_string(),
                        heading_level: None,
                        text: s.to_string(),
                        html_content: None,
                    });
                }
            }
        }
    }
    out
}

async fn mistral_describe_image(api_key: &str, bytes: &[u8], filename: &str) -> Result<ExtractedBlock, String> {
    if api_key.trim().is_empty() {
        return Err("MISTRAL_API_KEY is not configured.".to_string());
    }
    let ext = crate::services::intake::extension_of(filename);
    let mime = match ext.as_str() {
        "png" => "image/png",
        "tif" | "tiff" => "image/tiff",
        "bmp" => "image/bmp",
        _ => "image/jpeg",
    };
    let encoded = base64_encode(bytes);
    let data_url = format!("data:{mime};base64,{encoded}");
    let bearer = format!("Bearer {}", api_key.trim());

    let resp = laravel::http::client::post(format!("{MISTRAL_API_BASE}/chat/completions"))
        .header("Authorization", &bearer)
        .json(json!({
            "model": "pixtral-large-latest",
            "max_tokens": 1000,
            "messages": [{
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": "Describe this image in detail. Include any text visible in the image, the setting, people, objects, actions, and any other relevant details that would help someone understand what this image contains without seeing it."
                    },
                    {
                        "type": "image_url",
                        "image_url": data_url
                    }
                ]
            }]
        }))
        .await
        .map_err(|_| "Mistral vision request failed.".to_string())?;
    let status = resp.status().as_u16();
    let body: Value = resp
        .json()
        .map_err(|_| format!("Unreadable vision response from Mistral (HTTP {status})."))?;
    if status >= 400 {
        return Err(format!(
            "Mistral vision error ({status}): {}",
            extract_mistral_error(&body, status)
        ));
    }
    let content = body
        .pointer("/choices/0/message/content")
        .and_then(|c| {
            c.as_str().map(ToOwned::to_owned).or_else(|| {
                c.as_array().map(|arr| {
                    arr.iter()
                        .filter_map(|item| item.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
            })
        })
        .unwrap_or_default()
        .trim()
        .to_string();
    if content.is_empty() {
        return Err("Mistral vision returned an empty description.".to_string());
    }
    Ok(ExtractedBlock {
        kind: "paragraph".to_string(),
        heading_level: None,
        text: content.clone(),
        html_content: Some(format!("<p>{content}</p>")),
    })
}

/// Minimal standard Base64 encoder (no extra crate dependency).
fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_to_blocks_formats_timestamps() {
        let segs = vec![json!({ "start": 65.0, "end": 70.5, "text": "Yes, I signed it." })];
        let blocks = segments_to_blocks(&segs, "");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].text, "[01:05] Yes, I signed it.");
        assert!(
            blocks[0]
                .html_content
                .as_deref()
                .unwrap()
                .contains(r#"data-start="65.00""#)
        );
    }

    #[test]
    fn base64_encodes_rfc_vectors() {
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");
    }
}
