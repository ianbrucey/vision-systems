//! OCR behind a provider interface (004-D03 + v2 foundation upgrade).
//!
//! - `fixture`: deterministic local PDF text-layer reader using `lopdf`,
//!   with line/paragraph reconstruction so per-character newlines emitted
//!   by Word/court PDFs never shatter into 1-char text units. Sends nothing
//!   off the server.
//! - `datalab`: structured JSON contract (`output_format=json`,
//!   `paginate=true`, `mode=balanced`, `extras=exact_transcription,word_bboxes`)
//!   with async `request_check_url` polling and `page_range` chunking
//!   (adapted from `/Users/ianbruce/code/vision`). Gated by 004-O01: runs
//!   only when `OCR_PROVIDER=datalab` is explicitly set.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Value, json};

pub const CHUNK_PAGES: i32 = 25;

#[derive(Debug, Clone)]
pub struct PageOcr {
    /// 1-based page number in the document's file.
    pub page_number: i32,
    pub units: Vec<UnitDraft>,
    /// Full provider payload for this page (stored on `ocr_runs.raw_response`
    /// so we can re-normalize later without re-paying OCR).
    pub raw: Value,
    /// Amounts from the independent second read, when one ran (C16).
    pub second_read_amounts: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct UnitDraft {
    pub text: String,
    pub html_content: Option<String>,
    /// Canonical block type (`heading`, `paragraph`, `table`, `list_item`, etc.).
    pub kind: String,
    /// External provider ref (e.g. DataLab `/page/116/Text/6`).
    pub external_ref: Option<String>,
    /// Heading ancestry refs reported by DataLab (`level 1..6 -> external_ref`).
    pub section_hierarchy: BTreeMap<u8, String>,
    /// Normalized bounding box `{ x, y, w, h }` in 0..1 page coordinates.
    pub bbox: Value,
    pub confidence: Option<f64>,
}

pub enum Provider {
    Fixture,
    Datalab { api_key: String },
}

impl Provider {
    pub fn from_env() -> Self {
        match std::env::var("OCR_PROVIDER").as_deref() {
            Ok("datalab") => Provider::Datalab {
                api_key: std::env::var("DATALAB_API_KEY").unwrap_or_default(),
            },
            _ => Provider::Fixture,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Provider::Fixture => "fixture",
            Provider::Datalab { .. } => "datalab",
        }
    }

    pub fn mode(&self) -> &'static str {
        match self {
            Provider::Fixture => "text_layer",
            Provider::Datalab { .. } => "balanced",
        }
    }

    pub async fn read_page(&self, pdf: &[u8], page_number: i32) -> Result<PageOcr, String> {
        let mut results = self.read_range(pdf, page_number, page_number).await?;
        results
            .pop()
            .ok_or_else(|| "No OCR result returned for page.".to_string())
    }

    /// Read an inclusive 1-based page range. Chunking (e.g. 15 pages) keeps
    /// DataLab's `section_hierarchy` intact across pages while limiting retry
    /// scope on 100s-of-pages filings.
    pub async fn read_range(&self, pdf: &[u8], page_start: i32, page_end: i32) -> Result<Vec<PageOcr>, String> {
        match self {
            Provider::Fixture => fixture_read_range(pdf, page_start, page_end),
            Provider::Datalab { api_key } => datalab_read_range(api_key, pdf, page_start, page_end).await,
        }
    }
}

/// Local deterministic reader. Extracts each page independently so a single
/// `FIXTURE_FAIL` page fails alone without sinking the rest of the chunk.
fn fixture_read_range(pdf: &[u8], page_start: i32, page_end: i32) -> Result<Vec<PageOcr>, String> {
    let document = lopdf::Document::load_mem(pdf).map_err(|_| "unreadable PDF".to_string())?;
    let pages = document.get_pages();
    let second_read_amounts = amounts_in_raw_stream(pdf);
    let mut out = Vec::new();
    for page_number in page_start..=page_end {
        if !pages.contains_key(&(page_number as u32)) {
            return Err(format!("page {page_number} not found"));
        }
        let text = document
            .extract_text(&[page_number as u32])
            .map_err(|_| "the page could not be read".to_string())?;
        if text.contains("FIXTURE_FAIL") {
            return Err("The page could not be read.".to_string());
        }
        let units = units_from_text(&text);
        out.push(PageOcr {
            page_number,
            units,
            raw: json!({
                "provider": "fixture",
                "page": page_number,
                "text": text,
            }),
            second_read_amounts: second_read_amounts.clone(),
        });
    }
    Ok(out)
}

/// Submit a 1-based inclusive page range to DataLab as structured JSON with
/// pagination enabled, polling `request_check_url` until complete.
async fn datalab_read_range(api_key: &str, pdf: &[u8], page_start: i32, page_end: i32) -> Result<Vec<PageOcr>, String> {
    if api_key.is_empty() {
        return Err("Datalab is not configured.".to_string());
    }
    // DataLab `page_range` is 0-based inclusive.
    let zero_start = (page_start - 1).max(0);
    let zero_end = (page_end - 1).max(zero_start);
    let page_range = if zero_start == zero_end {
        zero_start.to_string()
    } else {
        format!("{zero_start}-{zero_end}")
    };

    let (http_status, mut body) = {
        let mut last_err = None;
        let mut found = None;
        for attempt in 0..4u64 {
            let response = laravel::http::client::post("https://www.datalab.to/api/v1/convert")
                .header("X-API-Key", api_key)
                .attach(
                    "file",
                    laravel::http::client::Attachment::from_data(pdf.to_vec(), "document.pdf"),
                )
                .form([
                    ("output_format", "json"),
                    ("mode", "balanced"),
                    ("paginate", "true"),
                    ("page_range", page_range.as_str()),
                    ("exact_transcription", "true"),
                    ("word_bboxes", "true"),
                    ("extras", "table_cell_bboxes,extract_links"),
                ])
                .await
                .map_err(|_| "The OCR service could not be reached.".to_string())?;

            let code = response.status().as_u16();
            let json_body: Value = response
                .json()
                .map_err(|_| format!("The OCR service returned an unreadable response (HTTP {code})."))?;

            if code == 429 || code == 503 {
                let msg = extract_api_error(&json_body, code);
                tracing::warn!(status = code, attempt, page_range, error = %msg, "Datalab throttled, backing off");
                last_err = Some(format!("OCR service error ({code}): {msg}"));
                if attempt < 3 {
                    let delay = [10u64, 20, 35][attempt as usize];
                    tokio::time::sleep(Duration::from_secs(delay)).await;
                    continue;
                }
                break;
            }
            found = Some((code, json_body));
            break;
        }
        match found {
            Some(pair) => pair,
            None => {
                return Err(last_err.unwrap_or_else(|| "OCR service rate limited.".to_string()));
            }
        }
    };

    // Surface immediate API errors (e.g. 400/401/422, invalid parameter, auth failure)
    // instead of falling through to a misleading timeout message.
    if http_status >= 400 || body.get("success").and_then(Value::as_bool) == Some(false) {
        let msg = extract_api_error(&body, http_status);
        tracing::warn!(status = http_status, page_range, error = %msg, "Datalab submit rejected");
        return Err(format!("OCR service error ({http_status}): {msg}"));
    }

    if body.get("status").and_then(Value::as_str) != Some("complete")
        && let Some(check_url) = body
            .get("request_check_url")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
    {
        for _ in 0..300 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let poll = laravel::http::client::get(&check_url)
                .header("X-API-Key", api_key)
                .await
                .map_err(|_| "Lost contact with the OCR service while polling.".to_string())?;
            let poll_status = poll.status().as_u16();
            body = poll
                .json()
                .map_err(|_| format!("The OCR service returned an unreadable poll response (HTTP {poll_status})."))?;
            if poll_status >= 400 || body.get("success").and_then(Value::as_bool) == Some(false) {
                let msg = extract_api_error(&body, poll_status);
                return Err(format!("OCR service poll error ({poll_status}): {msg}"));
            }
            match body.get("status").and_then(Value::as_str) {
                Some("complete") => break,
                Some("failed") | Some("error") => {
                    let msg = body
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("The OCR service failed to read this range.");
                    return Err(msg.to_string());
                }
                _ => continue,
            }
        }
    }

    if body.get("status").and_then(Value::as_str) != Some("complete")
        && body.get("json").is_none()
        && body.get("children").is_none()
    {
        tracing::warn!(page_range, keys = ?body.as_object().map(|m| m.keys().collect::<Vec<_>>()), "Datalab unexpected response");
        return Err(format!(
            "The OCR service did not finish cleanly (status={:?}).",
            body.get("status").and_then(Value::as_str)
        ));
    }

    let root = body.get("json").unwrap_or(&body);
    parse_datalab_json(root, page_start, page_end)
}

fn extract_api_error(body: &Value, code: u16) -> String {
    body.get("error")
        .and_then(Value::as_str)
        .or_else(|| body.get("detail").and_then(Value::as_str))
        .or_else(|| body.get("message").and_then(Value::as_str))
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("HTTP {code}: {body}"))
}

/// Parse DataLab's structured JSON tree (`children` -> pages -> `children` -> blocks)
/// into normalized `PageOcr` records. Pure function so it is fully unit-testable
/// offline and reusable by `renormalize(ocr_run_id)`.
pub fn parse_datalab_json(root: &Value, page_start: i32, page_end: i32) -> Result<Vec<PageOcr>, String> {
    let pages = root
        .get("children")
        .and_then(Value::as_array)
        .ok_or_else(|| "DataLab JSON is missing page children.".to_string())?;

    let mut out = Vec::new();
    for (idx, page) in pages.iter().enumerate() {
        // DataLab page numbers in `page` are typically 0-based.
        let reported_page = page.get("page").and_then(Value::as_i64).map(|p| p as i32 + 1);
        let fallback_page = page_start + idx as i32;
        let page_number = match reported_page {
            Some(p) if p >= page_start && p <= page_end => p,
            _ => fallback_page,
        };
        if page_number < page_start || page_number > page_end {
            continue;
        }

        let (page_w, page_h) = page_dimensions(page);
        let children = page
            .get("children")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        let mut units = Vec::new();
        for block in children {
            let block_type = block.get("block_type").and_then(Value::as_str).unwrap_or("Text");
            // Skip pure page chrome / empty decorative blocks if empty text.
            let html = block.get("html").and_then(Value::as_str).map(ToOwned::to_owned);
            let plain = html
                .as_deref()
                .map(strip_html)
                .or_else(|| block.get("text").and_then(Value::as_str).map(|t| t.trim().to_string()))
                .unwrap_or_default();
            if plain.is_empty() {
                continue;
            }

            let kind = match block_type {
                "SectionHeader" | "Title" => "heading",
                "Table" => "table",
                "ListItem" | "ListGroup" => "list_item",
                "PageHeader" | "PageFooter" => "chrome",
                "Caption" => "caption",
                "Footnote" => "footnote",
                _ => "paragraph",
            }
            .to_string();

            let external_ref = block.get("id").and_then(Value::as_str).map(ToOwned::to_owned);

            let mut section_hierarchy = BTreeMap::new();
            if let Some(map) = block.get("section_hierarchy").and_then(Value::as_object) {
                for (level_str, val) in map {
                    if let (Ok(level), Some(ref_id)) = (level_str.parse::<u8>(), val.as_str())
                        && (1..=6).contains(&level)
                        && !ref_id.is_empty()
                    {
                        section_hierarchy.insert(level, ref_id.to_string());
                    }
                }
            }

            let bbox = normalize_bbox(block.get("bbox"), page_w, page_h);
            let confidence = derive_confidence(block);

            units.push(UnitDraft {
                text: plain,
                html_content: html,
                kind,
                external_ref,
                section_hierarchy,
                bbox,
                confidence,
            });
        }

        out.push(PageOcr {
            page_number,
            units,
            raw: page.clone(),
            second_read_amounts: Vec::new(),
        });
    }

    // Guarantee one record per requested page (blank pages stay explicit, C13).
    for page_number in page_start..=page_end {
        if !out.iter().any(|p| p.page_number == page_number) {
            out.push(PageOcr {
                page_number,
                units: Vec::new(),
                raw: json!({ "provider": "datalab", "page": page_number - 1, "children": [] }),
                second_read_amounts: Vec::new(),
            });
        }
    }
    out.sort_by_key(|p| p.page_number);
    Ok(out)
}

fn page_dimensions(page: &Value) -> (f64, f64) {
    if let Some(arr) = page.get("bbox").and_then(Value::as_array)
        && arr.len() == 4
        && let (Some(x1), Some(y1), Some(x2), Some(y2)) =
            (arr[0].as_f64(), arr[1].as_f64(), arr[2].as_f64(), arr[3].as_f64())
    {
        let w = (x2 - x1).abs();
        let h = (y2 - y1).abs();
        if w > 0.0 && h > 0.0 {
            return (w, h);
        }
    }
    // Standard US Letter points fallback (612x792).
    (612.0, 792.0)
}

fn normalize_bbox(raw: Option<&Value>, page_w: f64, page_h: f64) -> Value {
    if let Some(arr) = raw.and_then(Value::as_array)
        && arr.len() == 4
        && let (Some(x1), Some(y1), Some(x2), Some(y2)) =
            (arr[0].as_f64(), arr[1].as_f64(), arr[2].as_f64(), arr[3].as_f64())
    {
        // If already normalized 0..1, keep as-is; otherwise divide by page dims.
        let scale_w = if x2 > 1.5 { page_w } else { 1.0 };
        let scale_h = if y2 > 1.5 { page_h } else { 1.0 };
        let x = (x1 / scale_w).clamp(0.0, 1.0);
        let y = (y1 / scale_h).clamp(0.0, 1.0);
        let w = ((x2 - x1).abs() / scale_w).clamp(0.0, 1.0 - x);
        let h = ((y2 - y1).abs() / scale_h).clamp(0.0, 1.0 - y);
        return json!({
            "x": x,
            "y": y,
            "w": w,
            "h": h,
            "raw": [x1, y1, x2, y2],
        });
    }
    json!({ "x": 0.0, "y": 0.0, "w": 1.0, "h": 0.05 })
}

/// Derive unit confidence from word-level confidences (`words[]` array or
/// inline `<span data-confidence="...">` attributes from `word_bboxes`),
/// falling back to block-level `confidence`/`score`.
fn derive_confidence(block: &Value) -> Option<f64> {
    if let Some(words) = block.get("words").and_then(Value::as_array) {
        let vals: Vec<f64> = words
            .iter()
            .filter_map(|w| w.get("confidence").and_then(Value::as_f64))
            .collect();
        if !vals.is_empty() {
            return Some(vals.iter().sum::<f64>() / vals.len() as f64);
        }
    }
    if let Some(html) = block.get("html").and_then(Value::as_str) {
        let vals = parse_span_confidences(html);
        if !vals.is_empty() {
            return Some(vals.iter().sum::<f64>() / vals.len() as f64);
        }
    }
    block
        .get("confidence")
        .and_then(Value::as_f64)
        .or_else(|| block.get("score").and_then(Value::as_f64))
}

fn parse_span_confidences(html: &str) -> Vec<f64> {
    let mut vals = Vec::new();
    let needle = "data-confidence=\"";
    let mut rest = html;
    while let Some(pos) = rest.find(needle) {
        rest = &rest[pos + needle.len()..];
        if let Some(end) = rest.find('"') {
            if let Ok(v) = rest[..end].parse::<f64>() {
                vals.push(v);
            }
            rest = &rest[end + 1..];
        } else {
            break;
        }
    }
    vals
}

/// Strip HTML tags while preserving checkbox ticked state (`[x]` / `[ ]`)
/// and decoding common entities (lesson from `dev-journal/domain-knowledge/datalab-ocr.md`).
pub fn strip_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut chars = html.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tag = String::new();
            for t in chars.by_ref() {
                if t == '>' {
                    break;
                }
                tag.push(t);
            }
            let lower = tag.trim().to_ascii_lowercase();
            if lower.starts_with("input") && lower.contains("checkbox") {
                if lower.contains("checked") {
                    out.push_str("[x] ");
                } else {
                    out.push_str("[ ] ");
                }
            } else if lower.starts_with("br")
                || lower.starts_with("/p")
                || lower.starts_with("/tr")
                || lower.starts_with("/li")
                || lower.starts_with("/div")
            {
                out.push('\n');
            } else if lower.starts_with("/td") || lower.starts_with("/th") {
                out.push_str(" | ");
            } else {
                out.push(' ');
            }
        } else {
            out.push(ch);
        }
    }
    decode_entities(&out)
        .lines()
        .map(collapse_whitespace)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Convert raw text-layer output into real paragraph units.
///
/// Crucially, `lopdf` emits a `\n` after almost every character/glyph run on
/// many court and Word-exported PDFs (which previously created ~1,200 1-char
/// rows per page). When a page looks glyph-split, we rejoin the text first
/// and break into logical paragraphs on double-breaks or sentence/heading cues.
pub fn units_from_text(text: &str) -> Vec<UnitDraft> {
    let paragraphs = reconstruct_paragraphs(text);
    let total = paragraphs.len().max(1) as f64;
    paragraphs
        .into_iter()
        .enumerate()
        .map(|(index, para)| {
            let is_heading = is_heading_line(&para, index);
            UnitDraft {
                kind: if is_heading {
                    "heading".to_string()
                } else {
                    "paragraph".to_string()
                },
                html_content: None,
                external_ref: None,
                section_hierarchy: BTreeMap::new(),
                bbox: json!({
                    "x": 0.08,
                    "y": index as f64 / total,
                    "w": 0.84,
                    "h": 1.0 / total,
                }),
                confidence: Some(0.99),
                text: para,
            }
        })
        .collect()
}

pub fn reconstruct_paragraphs(raw: &str) -> Vec<String> {
    let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
    let non_empty: Vec<&str> = normalized.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if non_empty.is_empty() {
        return Vec::new();
    }

    // Detect glyph-split output (e.g., avg line length <= 3 chars, or majority <= 2 chars).
    let short_count = non_empty.iter().filter(|l| l.chars().count() <= 2).count();
    let total_chars: usize = non_empty.iter().map(|l| l.chars().count()).sum();
    let avg_len = total_chars as f64 / non_empty.len() as f64;
    let is_glyph_split = non_empty.len() >= 12 && (avg_len <= 3.5 || short_count * 2 >= non_empty.len());

    if !is_glyph_split {
        // Normal text: respect blank-line paragraph breaks, otherwise keep lines
        // joined cleanly unless a line looks like a standalone heading.
        let mut out = Vec::new();
        for block in normalized.split("\n\n") {
            let lines: Vec<String> = block
                .lines()
                .map(collapse_whitespace)
                .filter(|l| !l.is_empty())
                .collect();
            if lines.is_empty() {
                continue;
            }
            if lines.len() == 1 {
                out.push(lines[0].clone());
            } else {
                // Separate leading ALL-CAPS heading line from body lines in the same block.
                for (i, line) in lines.iter().enumerate() {
                    if (i == 0 && is_heading_line(line, out.len()))
                        || (i == 1 && is_heading_line(&lines[0], out.len().saturating_sub(1)))
                    {
                        out.push(line.clone());
                    } else if let Some(last) = out.last_mut()
                        && i > 0
                        && !is_heading_line(line, i)
                        && !last.ends_with(['.', '!', '?', ':'])
                    {
                        last.push(' ');
                        last.push_str(line);
                    } else {
                        out.push(line.clone());
                    }
                }
            }
        }
        return out;
    }

    // Glyph-split reconstruction: join consecutive tokens, inserting spaces when
    // the original text had whitespace boundaries between runs or double newlines.
    let mut joined = String::with_capacity(normalized.len());
    let mut blank_run = 0usize;
    let mut pending_space = false;
    for raw_line in normalized.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            blank_run += 1;
            if blank_run >= 2 {
                if !joined.ends_with("\n\n") && !joined.is_empty() {
                    joined.push_str("\n\n");
                }
                pending_space = false;
            } else {
                pending_space = true;
            }
            continue;
        }
        blank_run = 0;
        let starts_with_ws = raw_line.starts_with(char::is_whitespace);
        if (pending_space || starts_with_ws)
            && !joined.is_empty()
            && !joined.ends_with(['\n', ' ', '(', '"', '“'])
            && !trimmed.starts_with([',', '.', ';', ':', ')', '!', '?', '”'])
        {
            joined.push(' ');
        }
        joined.push_str(trimmed);
        pending_space = raw_line.ends_with(char::is_whitespace);
    }

    // Chunk long unbroken runs into readable ~600-char paragraphs at sentence boundaries.
    let mut out = Vec::new();
    for para in joined.split("\n\n") {
        let clean = collapse_whitespace(para);
        if clean.is_empty() {
            continue;
        }
        if clean.len() <= 700 {
            out.push(clean);
            continue;
        }
        let mut buf = String::new();
        for part in clean.split_inclusive(['.', '!', '?']) {
            if !buf.is_empty() && buf.len() + part.len() > 650 {
                out.push(buf.trim().to_string());
                buf.clear();
            }
            buf.push_str(part);
        }
        if !buf.trim().is_empty() {
            out.push(buf.trim().to_string());
        }
    }
    out
}

fn is_heading_line(text: &str, index: usize) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > 120 {
        return false;
    }
    let has_alpha = trimmed.chars().any(|c| c.is_alphabetic());
    has_alpha && trimmed == trimmed.to_uppercase() && (index == 0 || trimmed.len() < 80)
}

/// Amounts ($1,234.56) visible in the raw content stream — the cheap
/// independent second read the fixture provider compares against
/// (addendum A-3). A disagreement flags the unit `needs_check`.
fn amounts_in_raw_stream(pdf: &[u8]) -> Vec<String> {
    let raw = String::from_utf8_lossy(pdf);
    let mut amounts = Vec::new();
    let mut current = String::new();
    for ch in raw.chars() {
        if ch == '$' {
            if !current.is_empty() {
                amounts.push(std::mem::take(&mut current));
            }
            current.push(ch);
        } else if !current.is_empty() && (ch.is_ascii_digit() || ch == ',' || ch == '.') {
            current.push(ch);
        } else if !current.is_empty() {
            amounts.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        amounts.push(current);
    }
    amounts.sort();
    amounts.dedup();
    amounts
}

pub fn amounts_in_text(text: &str) -> Vec<String> {
    amounts_in_raw_stream(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_html_preserves_checkbox_state() {
        let html = r#"<p><input type="checkbox" checked /> Admitted <input type="checkbox" /> Denied</p>"#;
        let out = strip_html(html);
        assert!(out.contains("[x] Admitted"));
        assert!(out.contains("[ ] Denied"));
    }

    #[test]
    fn glyph_split_text_reconstructs_into_real_paragraphs() {
        let mut s = String::new();
        for ch in "The past due balance is $2,318.40.".chars() {
            s.push(ch);
            s.push('\n');
        }
        let units = units_from_text(&s);
        assert_eq!(units.len(), 1);
        assert!(units[0].text.contains("balance"));
    }

    #[test]
    fn derives_confidence_from_word_bbox_spans() {
        let block = json!({
            "html": r#"<p><span data-confidence="0.90">Past</span> <span data-confidence="0.80">due</span></p>"#
        });
        let conf = derive_confidence(&block).expect("confidence");
        assert!((conf - 0.85).abs() < 0.001);
    }

    #[test]
    fn parse_datalab_json_extracts_sections_bbox_and_html() {
        let sample = json!({
            "children": [
                {
                    "page": 0,
                    "bbox": [0, 0, 612, 792],
                    "children": [
                        {
                            "id": "/page/0/SectionHeader/0",
                            "block_type": "SectionHeader",
                            "html": "<h2>AFFIRMATIVE DEFENSES</h2>",
                            "bbox": [72, 72, 540, 100],
                            "section_hierarchy": { "1": "/page/0/SectionHeader/0" }
                        },
                        {
                            "id": "/page/0/Text/1",
                            "block_type": "Text",
                            "html": "<p>First defense: statute of limitations.</p>",
                            "bbox": [72, 120, 540, 180],
                            "section_hierarchy": { "1": "/page/0/SectionHeader/0" },
                            "words": [{ "confidence": 0.98 }, { "confidence": 0.94 }]
                        }
                    ]
                }
            ]
        });
        let pages = parse_datalab_json(&sample, 1, 1).expect("parsed");
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].units.len(), 2);
        assert_eq!(pages[0].units[0].kind, "heading");
        assert_eq!(pages[0].units[1].external_ref.as_deref(), Some("/page/0/Text/1"));
        assert!((pages[0].units[1].confidence.unwrap() - 0.96).abs() < 0.001);
        assert!(pages[0].units[1].bbox["x"].as_f64().unwrap() > 0.1);
        assert!(pages[0].units[1].html_content.as_deref().unwrap().contains("<p>"));
    }
}
