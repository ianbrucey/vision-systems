use app::models::{AuditEvent, Organization, User};
use app::services::audit_logger::{AuditLogger, LogInput};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

async fn make_org() -> laravel::Result<Organization> {
    Organization::factory().create().await
}

async fn make_admin(org: &Organization) -> laravel::Result<User> {
    User::factory().admin().in_org(org.id).create().await
}

/// The hash the logger should have written, recomputed here from the
/// stored row with an independent canonical-JSON implementation written
/// from the contract, not copied from the logger.
fn expected_row_hash(event: &AuditEvent) -> String {
    let actor_part = event
        .actor_id
        .map_or_else(String::new, |id| id.to_string());
    let preimage = format!(
        "{}|{}|{}|{}|{}",
        event.prev_hash,
        event.event,
        actor_part,
        event.created_at,
        canonical_json(&event.payload),
    );
    hex::encode(Sha256::digest(preimage.as_bytes()))
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_unstable();
            let parts: Vec<String> = keys
                .iter()
                .map(|key| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).unwrap(),
                        canonical_json(&map[*key])
                    )
                })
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

#[laravel::test]
async fn it_chains_hashes_across_rows_for_one_org(
    _app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let first = AuditLogger::log(
        LogInput::new("team.created", json!({"team_id": "t1", "team_name": "Discovery"}))
            .actor(&admin),
    )
    .await?;
    let second = AuditLogger::log(
        LogInput::new("team.updated", json!({"team_id": "t1", "team_name": "Discovery II"}))
            .actor(&admin),
    )
    .await?;

    assert_eq!(
        first.prev_hash,
        "0000000000000000000000000000000000000000000000000000000000000000"
    );
    assert_eq!(second.prev_hash, first.row_hash);
    assert_eq!(first.row_hash, expected_row_hash(&first));
    assert_eq!(second.row_hash, expected_row_hash(&second));
    Ok(())
}

#[laravel::test]
async fn it_hashes_the_payload_independently_of_key_order(
    _app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    // Keys deliberately out of order, nested too: if the logger hashed the
    // raw JSON instead of the canonical form, the recomputed hash below
    // would not match.
    let event = AuditLogger::log(
        LogInput::new(
            "team.created",
            json!({"zulu": 1, "alpha": {"yankee": 2, "bravo": 3}, "mid": [3, 2, 1]}),
        )
        .actor(&admin),
    )
    .await?;

    assert_eq!(event.row_hash, expected_row_hash(&event));
    Ok(())
}

#[laravel::test]
async fn it_rejects_privileged_payload_keys_at_any_depth(
    _app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let result = AuditLogger::log(
        LogInput::new(
            "team.created",
            json!({"team_name": "Discovery", "details": {"reset_token": "abc"}}),
        )
        .actor(&admin),
    )
    .await;
    assert!(result.is_err(), "a token key must be rejected");

    let result = AuditLogger::log(
        LogInput::new("team.created", json!({"PASSWORD": "hunter2"})).actor(&admin),
    )
    .await;
    assert!(result.is_err(), "matching is case-insensitive");

    assert_eq!(AuditEvent::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn it_resolves_the_org_from_the_actor(_app: Application) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let event =
        AuditLogger::log(LogInput::new("auth.login", json!({})).actor(&admin)).await?;
    assert_eq!(event.org_id, org.id);
    assert_eq!(event.actor_id, Some(admin.id));
    Ok(())
}

#[laravel::test]
async fn it_falls_back_to_the_system_org_without_an_actor(
    _app: Application,
) -> laravel::Result<()> {
    let event = AuditLogger::log(LogInput::new("auth.login.failed", json!({}))).await?;
    assert_eq!(event.org_id, Organization::system_id());
    assert_eq!(event.actor_id, None);
    Ok(())
}

#[laravel::test]
async fn it_stores_ip_and_user_agent_from_the_payload(
    _app: Application,
) -> laravel::Result<()> {
    let org = make_org().await?;
    let admin = make_admin(&org).await?;

    let event = AuditLogger::log(
        LogInput::new(
            "auth.login",
            json!({"ip": "203.0.113.5", "user_agent": "TestAgent/1.0"}),
        )
        .actor(&admin),
    )
    .await?;
    assert_eq!(event.ip.as_deref(), Some("203.0.113.5"));
    assert_eq!(event.user_agent.as_deref(), Some("TestAgent/1.0"));
    Ok(())
}
