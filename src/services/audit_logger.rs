//! The sole writer of `audit_events` (S3-D06).
//!
//! Mirrors the old app's `AuditLogger::log` (001-D04, 001-D05, 001-D11):
//! payloads are checked for privileged keys before any DB work, the org is
//! resolved explicit → actor → System, writers for one org are serialized
//! with a per-org advisory lock, and each row's hash chains to the previous
//! row for that org, all inside one transaction. No other code writes to
//! `audit_events`; an architecture test enforces that.

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::{RoundMode, TimestampRound, Unit};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::models::{AuditEvent, Organization, User};

/// Payload keys that must never be written to an audit row, matched
/// case-insensitively at any depth (001-D04).
const BLOCKED_KEY_PARTS: &[&str] = &["password", "secret", "token", "hash", "recovery"];

/// The 64-zero hash used as `prev_hash` for an org's first audit row.
const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// What to write. Only `event` and `payload` are required; everything
/// else defaults to none and is set with the builder methods.
pub struct LogInput<'a> {
    pub event: &'a str,
    pub actor: Option<&'a User>,
    pub payload: Value,
    pub auditable_type: Option<&'a str>,
    pub auditable_id: Option<Uuid>,
    pub matter_id: Option<Uuid>,
    pub explicit_org_id: Option<Uuid>,
}

impl<'a> LogInput<'a> {
    pub fn new(event: &'a str, payload: Value) -> Self {
        Self {
            event,
            actor: None,
            payload,
            auditable_type: None,
            auditable_id: None,
            matter_id: None,
            explicit_org_id: None,
        }
    }

    pub fn actor(mut self, actor: &'a User) -> Self {
        self.actor = Some(actor);
        self
    }

    /// Set the actor when it may not exist (failed logins, anonymous
    /// events). A `None` actor resolves to the System org.
    pub fn actor_opt(mut self, actor: Option<&'a User>) -> Self {
        self.actor = actor;
        self
    }

    pub fn auditable(mut self, kind: &'a str, id: Uuid) -> Self {
        self.auditable_type = Some(kind);
        self.auditable_id = Some(id);
        self
    }

    pub fn matter(mut self, id: Uuid) -> Self {
        self.matter_id = Some(id);
        self
    }

    pub fn org(mut self, id: Uuid) -> Self {
        self.explicit_org_id = Some(id);
        self
    }
}

pub struct AuditLogger;

impl AuditLogger {
    /// Write one audit row. The payload's top-level `ip` and `user_agent`
    /// keys, when present, are also copied to the row's columns.
    pub async fn log(input: LogInput<'_>) -> laravel::Result<AuditEvent> {
        assert_no_privileged_keys(&input.payload)?;

        let org_id = input
            .explicit_org_id
            .or_else(|| input.actor.and_then(|actor| actor.org_id))
            .unwrap_or_else(Organization::system_id);

        db::transaction(async |_tx| {
            // Serialize writers for this org so the hash chain cannot fork.
            let org_id_text = org_id.to_string();
            db::query!("SELECT pg_advisory_xact_lock(hashtext({org_id_text}))")
                .select_one()
                .await?;

            let prev_hash = AuditEvent::query()
                .filter(AuditEvent::org_id.eq(org_id))
                .order_by(AuditEvent::created_at.desc())
                .order_by(AuditEvent::id.desc())
                .first()
                .await?
                .map(|event| event.row_hash)
                .unwrap_or_else(|| GENESIS_HASH.to_owned());

            // `created_at` is truncated to microseconds before hashing and
            // inserting: Postgres `timestamptz` stores microseconds, so the
            // hashed value must equal the stored value or the chain could
            // never be re-verified from the stored rows.
            let created_at = laravel::now()
                .timestamp()
                .round(
                    TimestampRound::new()
                        .smallest(Unit::Microsecond)
                        .mode(RoundMode::Trunc),
                )
                .map_err(|error| laravel::Error::msg(error.to_string()))?;
            let row_hash = compute_row_hash(
                &prev_hash,
                input.event,
                input.actor.map(|actor| actor.id),
                &created_at.to_string(),
                &input.payload,
            );

            let ip = input
                .payload
                .get("ip")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let user_agent = input
                .payload
                .get("user_agent")
                .and_then(Value::as_str)
                .map(str::to_owned);

            create!(AuditEvent {
                org_id: org_id,
                actor_id: input.actor.map(|actor| actor.id),
                event: input.event,
                auditable_type: input.auditable_type,
                auditable_id: input.auditable_id,
                matter_id: input.matter_id,
                ip: ip,
                user_agent: user_agent,
                payload: input.payload,
                prev_hash: prev_hash,
                row_hash: row_hash,
                created_at: created_at,
            })
            .await
        })
        .await
    }
}

/// sha256 over `prev_hash|event|actor_id|created_at|canonical_json`,
/// where `created_at` is ISO-8601 and the JSON is canonical: object keys
/// sorted recursively, no whitespace, no escaping (001-D05).
fn compute_row_hash(
    prev_hash: &str,
    event: &str,
    actor_id: Option<u64>,
    created_at: &str,
    payload: &Value,
) -> String {
    let actor_part = actor_id.map_or_else(String::new, |id| id.to_string());
    let preimage = format!(
        "{prev_hash}|{event}|{actor_part}|{created_at}|{}",
        canonical_json(payload)
    );
    let digest = Sha256::digest(preimage.as_bytes());
    hex::encode(digest)
}

/// Canonical JSON: object keys sorted recursively, compact, no escaping.
fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|key| format!("{}:{}", serde_json::to_string(key).unwrap(), canonical_json(&map[*key])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).unwrap(),
    }
}

/// Reject a payload whose keys contain a blocked part, at any depth.
/// Runs before any DB work so a rejected write leaves nothing behind.
fn assert_no_privileged_keys(value: &Value) -> laravel::Result<()> {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let lower = key.to_lowercase();
                if BLOCKED_KEY_PARTS
                    .iter()
                    .any(|part| lower.contains(part))
                {
                    return Err(laravel::Error::msg(format!(
                        "refusing to audit a payload containing key '{key}'"
                    )));
                }
                assert_no_privileged_keys(child)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                assert_no_privileged_keys(item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
