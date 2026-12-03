use laravel::http::{HeaderMap, Json, StatusCode};
use serde_json::{Value, json};

use crate::engine::signature;
use crate::models::Flow;
use crate::services::start_run::start_run;

pub async fn receive(
    flow: Flow,
    headers: HeaderMap,
    body: String,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    if body.len() > 64 * 1024 {
        return Err(laravel::abort_with(413, "payload too large"));
    }
    let sig = headers
        .get("x-flowgate-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if !signature::verify(&flow.webhook_secret, body.as_bytes(), sig) {
        return Err(laravel::abort_with(401, "invalid signature"));
    }
    let payload: Value = serde_json::from_str(&body)
        .ok()
        .filter(|v: &Value| v.is_object())
        .ok_or_else(|| laravel::abort_with(400, "body must be a JSON object"))?;

    let run = start_run(&flow, "webhook", payload).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "run": run.id }))))
}
