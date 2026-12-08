//! Shared helpers for writing audit events from handlers.

use laravel::http::Request;
use serde_json::{Value, json};

/// Merge the request's client IP and user agent into an audit payload.
/// The logger copies these top-level keys to the row's columns.
pub fn with_request(request: &Request, mut payload: Value) -> Value {
    if let Value::Object(map) = &mut payload {
        map.insert("ip".to_string(), json!(request.ip().to_string()));
        if let Some(agent) = request.header("user-agent") {
            map.insert("user_agent".to_string(), json!(agent));
        }
    }
    payload
}
