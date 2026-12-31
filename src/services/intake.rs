//! Multi-format document intake dispatcher matching every file type accepted
//! by `/Users/ianbruce/code/vision/backend/ingestion/dispatcher.py`, while
//! keeping `vision-systems`' stronger guarantees:
//! - Original uploaded bytes are always preserved untouched (`files`).
//! - Tenant keys (`org_id`, `matter_id`) live on every row.
//! - Non-OCR formats (`.md`, `.txt`, `.csv`, `.docx`) extract structured
//!   `sections` + `text_units` locally and immediately feed Postgres FTS.
//! - Formats awaiting an external cloud provider (images/audio when offline,
//!   or `.xlsx`/`.doc`/unknown) are stored safely with status `stored` so
//!   nothing is lost or falsely rejected.

use laravel::model::{create, update};
use serde_json::json;

use crate::models::{Document, DocumentPage, OcrRun, Section, TextUnit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Pdf,
    Image,
    Docx,
    Doc,
    Csv,
    Xlsx,
    Markdown,
    Audio,
    Generic,
}

impl FileKind {
    pub fn from_filename(name: &str) -> Self {
        let ext = extension_of(name);
        match ext.as_str() {
            "pdf" => Self::Pdf,
            "jpg" | "jpeg" | "png" | "tiff" | "tif" | "bmp" => Self::Image,
            "docx" => Self::Docx,
            "doc" => Self::Doc,
            "csv" => Self::Csv,
            "xlsx" | "xls" => Self::Xlsx,
            "md" | "markdown" | "txt" => Self::Markdown,
            "m4a" | "mp3" | "wav" | "ogg" | "flac" | "webm" | "mp4" => Self::Audio,
            _ => Self::Generic,
        }
    }

    pub fn db_label(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Image => "image",
            Self::Docx => "docx",
            Self::Doc => "doc",
            Self::Csv => "csv",
            Self::Xlsx => "xlsx",
            Self::Markdown => "markdown",
            Self::Audio => "audio",
            Self::Generic => "file",
        }
    }
}

pub fn extension_of(name: &str) -> String {
    std::path::Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

pub fn title_from_filename(name: &str) -> String {
    let path = std::path::Path::new(name);
    path.file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(name)
        .to_string()
}

#[derive(Debug, Clone)]
pub struct ExtractedBlock {
    pub kind: String,
    pub heading_level: Option<i32>,
    pub text: String,
    pub html_content: Option<String>,
}

/// Extract structured blocks locally for text-bearing non-PDF formats.
/// Returns `(provider_name, blocks)`. Empty blocks mean "store only".
pub fn extract_local(kind: FileKind, bytes: &[u8]) -> (&'static str, Vec<ExtractedBlock>) {
    match kind {
        FileKind::Markdown => ("markdown-parser", parse_markdown(bytes)),
        FileKind::Csv => ("csv-parser", parse_csv(bytes)),
        FileKind::Docx => ("docx-parser", parse_docx(bytes)),
        FileKind::Doc => ("doc-libreoffice", parse_doc_via_libreoffice(bytes)),
        FileKind::Xlsx => ("xlsx-parser", parse_xlsx(bytes)),
        FileKind::Image => ("image-store", Vec::new()),
        FileKind::Audio => ("audio-store", Vec::new()),
        FileKind::Generic | FileKind::Pdf => ("passthrough", Vec::new()),
    }
}

/// Persist extracted blocks for a single-part non-PDF document directly into
/// `document_pages`, `ocr_runs`, `sections`, and `text_units` so it is
/// immediately searchable via Postgres FTS. When no blocks were extracted
/// (e.g., audio awaiting transcription, or generic passthrough file), the
/// page status is recorded as `stored`.
pub async fn persist_non_pdf(
    document: &Document,
    page: &mut DocumentPage,
    provider: &str,
    blocks: Vec<ExtractedBlock>,
    original_name: &str,
) -> laravel::Result<()> {
    let run = create!(OcrRun {
        document_page_id: page.id,
        provider: provider.to_string(),
        mode: "native".to_string(),
        raw_response: Some(json!({
            "provider": provider,
            "original_name": original_name,
            "block_count": blocks.len(),
        })),
    })
    .await?;

    if blocks.is_empty() {
        update!(page {
            status: "stored".to_string(),
            failure_reason: None::<String>
        })
        .await?;
        return Ok(());
    }

    let root = create!(Section {
        org_id: document.org_id,
        matter_id: document.matter_id,
        document_id: document.id,
        heading_level: 0,
        title: document.title.clone(),
        page_start: 1,
        page_end: Some(1),
        heading_chain: json!([document.title.clone()]),
    })
    .await?;

    let mut current_section_id = root.id;
    let mut section_counts: std::collections::HashMap<laravel::str::Uuid, i32> = std::collections::HashMap::new();
    let mut heading_stack: Vec<(i32, laravel::str::Uuid, String)> = Vec::new();
    let total = blocks.len().max(1) as f64;

    for (idx, block) in blocks.into_iter().enumerate() {
        if let Some(level) = block.heading_level {
            let level = level.clamp(1, 6);
            while heading_stack.last().is_some_and(|(l, _, _)| *l >= level) {
                heading_stack.pop();
            }
            let parent_id = heading_stack.last().map(|(_, id, _)| *id).or(Some(root.id));
            let mut chain: Vec<String> = heading_stack.iter().map(|(_, _, t)| t.clone()).collect();
            let title: String = block.text.chars().take(240).collect();
            chain.push(title.clone());
            let sec = create!(Section {
                org_id: document.org_id,
                matter_id: document.matter_id,
                document_id: document.id,
                parent_id,
                heading_level: level,
                title: title.clone(),
                page_start: 1,
                page_end: Some(1),
                heading_chain: json!(chain),
            })
            .await?;
            heading_stack.push((level, sec.id, title));
            current_section_id = sec.id;
        }

        create!(TextUnit {
            org_id: document.org_id,
            matter_id: document.matter_id,
            document_id: document.id,
            document_page_id: page.id,
            ocr_run_id: run.id,
            section_id: Some(current_section_id),
            sequence: idx as i32 + 1,
            kind: block.kind,
            text: block.text,
            html_content: block.html_content,
            bbox: json!({
                "x": 0.06,
                "y": idx as f64 / total,
                "w": 0.88,
                "h": 1.0 / total,
            }),
            confidence: Some(1.0),
            needs_check: false,
        })
        .await?;
        *section_counts.entry(current_section_id).or_insert(0) += 1;
    }

    for (sec_id, block_count) in section_counts {
        if let Some(mut sec) = Section::find(sec_id).await? {
            update!(sec { block_count }).await?;
        }
    }

    update!(page {
        status: "read".to_string(),
        failure_reason: None::<String>
    })
    .await?;
    Ok(())
}

/// Pure-Rust Markdown / plain-text parser supporting headings, fenced code
/// blocks, list items, and paragraphs.
pub fn parse_markdown(bytes: &[u8]) -> Vec<ExtractedBlock> {
    let text = String::from_utf8_lossy(bytes);
    let mut blocks = Vec::new();
    let mut para_buf: Vec<String> = Vec::new();
    let mut code_buf: Vec<String> = Vec::new();
    let mut in_code = false;

    let flush_para = |buf: &mut Vec<String>, out: &mut Vec<ExtractedBlock>| {
        if buf.is_empty() {
            return;
        }
        let joined = buf.join(" ");
        buf.clear();
        let trimmed = joined.trim();
        if !trimmed.is_empty() {
            out.push(ExtractedBlock {
                kind: "paragraph".to_string(),
                heading_level: None,
                text: trimmed.to_string(),
                html_content: None,
            });
        }
    };

    for raw_line in text.replace("\r\n", "\n").lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") {
            if in_code {
                let code = code_buf.join("\n");
                code_buf.clear();
                in_code = false;
                if !code.trim().is_empty() {
                    blocks.push(ExtractedBlock {
                        kind: "code".to_string(),
                        heading_level: None,
                        text: code,
                        html_content: None,
                    });
                }
            } else {
                flush_para(&mut para_buf, &mut blocks);
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_buf.push(raw_line.to_string());
            continue;
        }
        if trimmed.is_empty() {
            flush_para(&mut para_buf, &mut blocks);
            continue;
        }
        if let Some((level, title)) = parse_atx_heading(trimmed) {
            flush_para(&mut para_buf, &mut blocks);
            blocks.push(ExtractedBlock {
                kind: "heading".to_string(),
                heading_level: Some(level),
                text: title,
                html_content: None,
            });
            continue;
        }
        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("• "))
        {
            flush_para(&mut para_buf, &mut blocks);
            blocks.push(ExtractedBlock {
                kind: "list_item".to_string(),
                heading_level: None,
                text: item.trim().to_string(),
                html_content: None,
            });
            continue;
        }
        para_buf.push(trimmed.to_string());
    }
    if in_code && !code_buf.is_empty() {
        blocks.push(ExtractedBlock {
            kind: "code".to_string(),
            heading_level: None,
            text: code_buf.join("\n"),
            html_content: None,
        });
    }
    flush_para(&mut para_buf, &mut blocks);
    blocks
}

fn parse_atx_heading(line: &str) -> Option<(i32, String)> {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&hashes) && line.as_bytes().get(hashes) == Some(&b' ') {
        let title = line[hashes..].trim().trim_end_matches('#').trim();
        if !title.is_empty() {
            return Some((hashes as i32, title.to_string()));
        }
    }
    None
}

/// Pure-Rust CSV parser handling quoted commas and escaped quotes.
pub fn parse_csv(bytes: &[u8]) -> Vec<ExtractedBlock> {
    let text = String::from_utf8_lossy(bytes);
    let mut blocks = Vec::new();
    for (idx, line) in text.replace("\r\n", "\n").lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cells = split_csv_line(line);
        let row_text = cells.iter().map(|c| c.trim()).collect::<Vec<_>>().join(" | ");
        if row_text.trim().is_empty() {
            continue;
        }
        blocks.push(ExtractedBlock {
            kind: if idx == 0 { "heading" } else { "table" }.to_string(),
            heading_level: if idx == 0 { Some(1) } else { None },
            text: row_text,
            html_content: None,
        });
    }
    blocks
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => out.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    out.push(cur);
    out
}

/// Extract paragraphs and heading styles from a `.docx` archive's
/// `word/document.xml` using the system `unzip` tool. Original bytes stay
/// untouched in storage; returns empty if `unzip` is unavailable or fails.
pub fn parse_docx(bytes: &[u8]) -> Vec<ExtractedBlock> {
    let temp = std::env::temp_dir().join(format!("vs-docx-{}.docx", laravel::str::uuid()));
    if std::fs::write(&temp, bytes).is_err() {
        return Vec::new();
    }
    let output = std::process::Command::new("unzip")
        .arg("-p")
        .arg(&temp)
        .arg("word/document.xml")
        .output();
    let _ = std::fs::remove_file(&temp);
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let xml = String::from_utf8_lossy(&output.stdout);
    extract_docx_xml_paragraphs(&xml)
}

fn extract_docx_xml_paragraphs(xml: &str) -> Vec<ExtractedBlock> {
    let mut blocks = Vec::new();
    for part in xml.split("<w:p").skip(1) {
        let Some(p_body) = part.split("</w:p>").next() else {
            continue;
        };
        let heading_level = detect_docx_heading_level(p_body);
        let mut text = String::new();
        for t_part in p_body.split("<w:t").skip(1) {
            if let Some(after_gt) = t_part.split_once('>').map(|(_, rest)| rest)
                && let Some(content) = after_gt.split("</w:t>").next()
            {
                text.push_str(content);
            }
        }
        let clean = decode_xml_entities(&text).trim().to_string();
        if clean.is_empty() {
            continue;
        }
        blocks.push(ExtractedBlock {
            kind: if heading_level.is_some() {
                "heading"
            } else {
                "paragraph"
            }
            .to_string(),
            heading_level,
            text: clean,
            html_content: None,
        });
    }
    blocks
}

fn detect_docx_heading_level(p_body: &str) -> Option<i32> {
    let lower = p_body.to_ascii_lowercase();
    for lvl in 1..=6 {
        let marker = format!("w:val=\"heading{lvl}\"");
        let marker_alt = format!("w:val=\"heading {lvl}\"");
        if lower.contains(&marker) || lower.contains(&marker_alt) {
            return Some(lvl);
        }
    }
    None
}

fn decode_xml_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Convert legacy `.doc` to a temporary `.docx` using LibreOffice headless
/// (`soffice`), extract paragraphs, and keep the original `.doc` untouched.
fn parse_doc_via_libreoffice(bytes: &[u8]) -> Vec<ExtractedBlock> {
    let dir = std::env::temp_dir().join(format!("vs-doc-{}", laravel::str::uuid()));
    if std::fs::create_dir_all(&dir).is_err() {
        return Vec::new();
    }
    let input = dir.join("in.doc");
    if std::fs::write(&input, bytes).is_err() {
        let _ = std::fs::remove_dir_all(&dir);
        return Vec::new();
    }
    let status = std::process::Command::new("soffice")
        .arg("--headless")
        .arg("--convert-to")
        .arg("docx")
        .arg("--outdir")
        .arg(&dir)
        .arg(&input)
        .status();
    let docx_bytes = if status.is_ok_and(|s| s.success()) {
        std::fs::read(dir.join("in.docx")).ok()
    } else {
        None
    };
    let _ = std::fs::remove_dir_all(&dir);
    docx_bytes.map(|b| parse_docx(&b)).unwrap_or_default()
}

/// Parse `.xlsx` spreadsheets natively using `unzip` on `xl/sharedStrings.xml`,
/// `xl/workbook.xml`, and `xl/worksheets/sheet*.xml` (no Python/openpyxl needed).
pub fn parse_xlsx(bytes: &[u8]) -> Vec<ExtractedBlock> {
    let temp = std::env::temp_dir().join(format!("vs-xlsx-{}.xlsx", laravel::str::uuid()));
    if std::fs::write(&temp, bytes).is_err() {
        return Vec::new();
    }
    let read_entry = |entry: &str| -> Option<String> {
        let out = std::process::Command::new("unzip")
            .arg("-p")
            .arg(&temp)
            .arg(entry)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let shared = read_entry("xl/sharedStrings.xml")
        .map(|xml| parse_xlsx_shared_strings(&xml))
        .unwrap_or_default();
    let sheet_names = read_entry("xl/workbook.xml")
        .map(|xml| parse_xlsx_sheet_names(&xml))
        .unwrap_or_default();
    let mut blocks = Vec::new();
    for idx in 1..=20 {
        let Some(sheet_xml) = read_entry(&format!("xl/worksheets/sheet{idx}.xml")) else {
            break;
        };
        let sheet_title = sheet_names
            .get(idx - 1)
            .cloned()
            .unwrap_or_else(|| format!("Sheet {idx}"));
        let rows = parse_xlsx_sheet_rows(&sheet_xml, &shared);
        if rows.is_empty() {
            continue;
        }
        blocks.push(ExtractedBlock {
            kind: "heading".to_string(),
            heading_level: Some(1),
            text: sheet_title,
            html_content: None,
        });
        for row in rows {
            blocks.push(ExtractedBlock {
                kind: "table".to_string(),
                heading_level: None,
                text: row,
                html_content: None,
            });
        }
    }
    let _ = std::fs::remove_file(&temp);
    blocks
}

fn parse_xlsx_shared_strings(xml: &str) -> Vec<String> {
    xml.split("<si")
        .skip(1)
        .map(|si| {
            let mut text = String::new();
            for t in si.split("<t").skip(1) {
                if let Some(after) = t.split_once('>').map(|(_, r)| r)
                    && let Some(val) = after.split("</t>").next()
                {
                    text.push_str(val);
                }
            }
            decode_xml_entities(&text)
        })
        .collect()
}

fn parse_xlsx_sheet_names(xml: &str) -> Vec<String> {
    xml.split("<sheet ")
        .skip(1)
        .filter_map(|tag| {
            let start = tag.find("name=\"")? + 6;
            let rest = &tag[start..];
            let end = rest.find('"')?;
            Some(decode_xml_entities(&rest[..end]))
        })
        .collect()
}

fn parse_xlsx_sheet_rows(xml: &str, shared: &[String]) -> Vec<String> {
    let mut rows = Vec::new();
    for row_part in xml.split("<row").skip(1) {
        let Some(row_body) = row_part.split("</row>").next() else {
            continue;
        };
        let mut cells = Vec::new();
        for cell in row_body.split("<c ").skip(1) {
            let Some(cell_body) = cell.split("</c>").next() else {
                continue;
            };
            let is_shared = cell_body.contains("t=\"s\"");
            let is_inline = cell_body.contains("t=\"inlineStr\"");
            let value = if is_inline {
                cell_body
                    .split("<t")
                    .skip(1)
                    .find_map(|t| t.split_once('>').and_then(|(_, r)| r.split("</t>").next()))
                    .map(decode_xml_entities)
                    .unwrap_or_default()
            } else {
                let raw = cell_body
                    .split("<v>")
                    .nth(1)
                    .and_then(|v| v.split("</v>").next())
                    .unwrap_or_default();
                if is_shared {
                    raw.parse::<usize>()
                        .ok()
                        .and_then(|i| shared.get(i).cloned())
                        .unwrap_or_default()
                } else {
                    decode_xml_entities(raw)
                }
            };
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                cells.push(trimmed.to_string());
            }
        }
        if !cells.is_empty() {
            rows.push(cells.join(" | "));
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_vision_extensions() {
        assert_eq!(FileKind::from_filename("motion.PDF"), FileKind::Pdf);
        assert_eq!(FileKind::from_filename("scan.tiff"), FileKind::Image);
        assert_eq!(FileKind::from_filename("draft.docx"), FileKind::Docx);
        assert_eq!(FileKind::from_filename("ledger.xlsx"), FileKind::Xlsx);
        assert_eq!(FileKind::from_filename("costs.csv"), FileKind::Csv);
        assert_eq!(FileKind::from_filename("notes.md"), FileKind::Markdown);
        assert_eq!(FileKind::from_filename("depo.m4a"), FileKind::Audio);
        assert_eq!(FileKind::from_filename("archive.zip"), FileKind::Generic);
    }

    #[test]
    fn parses_markdown_headings_lists_and_paragraphs() {
        let md = b"# Motion\n\nFirst paragraph.\n- Point one\n- Point two\n";
        let blocks = parse_markdown(md);
        assert_eq!(blocks.len(), 4);
        assert_eq!(blocks[0].heading_level, Some(1));
        assert_eq!(blocks[1].kind, "paragraph");
        assert_eq!(blocks[2].kind, "list_item");
    }

    #[test]
    fn parses_csv_with_quoted_commas() {
        let csv = b"Party,Amount\n\"Smith, John\",\"$1,200.00\"\n";
        let blocks = parse_csv(csv);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].kind, "heading");
        assert!(blocks[1].text.contains("Smith, John | $1,200.00"));
    }

    #[test]
    fn parses_docx_xml_paragraphs_and_headings() {
        let xml = r#"<w:document><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>FACTS</w:t></w:r></w:p><w:p><w:r><w:t>Body &amp; detail.</w:t></w:r></w:p></w:body></w:document>"#;
        let blocks = extract_docx_xml_paragraphs(xml);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].heading_level, Some(1));
        assert_eq!(blocks[1].text, "Body & detail.");
    }
}
