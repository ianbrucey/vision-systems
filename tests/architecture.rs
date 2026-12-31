//! Architecture tests: invariants about the shape of the code itself.
//! These are plain unit tests (no app boot, no database).

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Audit rows are written only by `AuditLogger` (S3-D06). No other code
/// may create or update audit rows, or touch the table in raw SQL. Reads
/// (the audit log page) go through the model query builder and are allowed.
/// The allowlist is the definition files: the logger itself, the model
/// (definition plus its append-only guards), the org relation, and the
/// module re-export.
#[test]
fn audit_events_are_written_only_by_the_audit_logger() {
    let allowlist = [
        src_dir().join("services/audit_logger.rs"),
        src_dir().join("models/audit_event.rs"),
        src_dir().join("models/organization.rs"),
        src_dir().join("models/mod.rs"),
    ];
    let mut offenders = Vec::new();

    for path in rust_files(&src_dir()) {
        if allowlist.contains(&path) {
            continue;
        }
        let contents = fs::read_to_string(&path).unwrap();
        let rel = path.strip_prefix(src_dir()).unwrap().to_path_buf();
        if contents.contains("create!(AuditEvent") {
            offenders.push(format!("{rel:?}: creates AuditEvent rows"));
        }
        if contents.contains("update!(AuditEvent") {
            offenders.push(format!("{rel:?}: updates AuditEvent rows"));
        }
        if contents.contains("\"audit_events\"") {
            offenders.push(format!("{rel:?}: references the audit_events table in SQL"));
        }
    }

    assert!(
        offenders.is_empty(),
        "audit writes outside the logger:\n{}",
        offenders.join("\n")
    );
}

/// The invite form must never default to the org_admin role. The role
/// options list starts with org_admin (old-app matrix order), so a
/// `roleOptions[0]` default silently invites every new user as an admin
/// unless the inviter notices and changes it.
#[test]
fn invite_form_does_not_default_to_org_admin() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/pages/admin/Invitations.tsx");
    let contents = fs::read_to_string(&page).unwrap();
    assert!(
        !contents.contains("roleOptions[0]"),
        "invite form defaults to roleOptions[0], which is org_admin"
    );
    assert!(
        contents.contains("includes('attorney')"),
        "invite form should default to the attorney role"
    );
}

/// Door 1 (docs/ui-standards.md): no raw hex in components. Colors come
/// from the theme token sets in resources/css/app.css, exposed to Tailwind
/// as utilities (bg-bg, text-mut, border-line-strong, bg-acc, ...). The CSS
/// token definitions themselves are the one home for hex values and are
/// not scanned here.
#[test]
fn react_components_use_theme_tokens_not_raw_hex() {
    fn tsx_files(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "tsx" || ext == "ts") {
                    files.push(path);
                }
            }
        }
        files.sort();
        files
    }

    fn has_raw_hex(contents: &str) -> bool {
        // Mirrors the door regex `#[0-9a-fA-F]{6}\b`: a run of exactly six
        // hex digits after `#`, ending at a word boundary.
        let bytes = contents.as_bytes();
        for start in 0..bytes.len() {
            if bytes[start] != b'#' {
                continue;
            }
            let mut end = start + 1;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end - start - 1 == 6 {
                return true;
            }
        }
        false
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js");
    let mut offenders = Vec::new();
    for path in tsx_files(&root) {
        let contents = fs::read_to_string(&path).unwrap();
        if has_raw_hex(&contents) {
            let rel = path.strip_prefix(&root).unwrap().to_path_buf();
            offenders.push(format!("{rel:?}: contains a raw hex color"));
        }
    }

    assert!(
        offenders.is_empty(),
        "raw hex colors in React components (use theme tokens):\n{}",
        offenders.join("\n")
    );
}
