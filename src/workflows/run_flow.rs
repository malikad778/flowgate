use std::collections::BTreeMap;

use laravel::http::client;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{self, Run, workflow};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::condition::evaluate;
use crate::engine::graph::{DelayUnit, Graph, HttpMethod, NodeKind};
use crate::engine::template::render;
use crate::http::handlers::approvals;
use crate::models::{FlowRun, FlowVersion};

#[derive(Queueable)]
pub struct RunFlow {
    pub flow_run_id: i64,
}

#[derive(Clone, Serialize, Deserialize)]
struct Loaded {
    graph: Graph,
    trigger: Value,
}

#[workflow(name = "flows.run")]
impl RunFlow {
    async fn handle(self, run: &Run) -> laravel::Result<String> {
        // 1. Load graph + trigger ONCE. The recorded output pins the version for the whole run.
        let loaded: Loaded = run
            .step("load flow", async {
                let missing = || workflow::fatal(laravel::abort_with(404, "flow run not found"));
                let flow_run = FlowRun::find(self.flow_run_id).await?.ok_or_else(missing)?;
                let version = FlowVersion::find(flow_run.flow_version_id)
                    .await?
                    .ok_or_else(missing)?;
                let graph = Graph::parse(&version.graph)
                    .map_err(|e| workflow::fatal(laravel::abort_with(422, e)))?;
                let trigger: Value = serde_json::from_str(&flow_run.trigger).unwrap_or(Value::Null);
                Ok::<_, laravel::Error>(Loaded { graph, trigger })
            })
            .await?;

        let mut ctx = json!({ "trigger": loaded.trigger, "steps": {} });

        // 2. Interpret nodes top to bottom.
        for node in &loaded.graph.nodes {
            run.set_attribute("current_step", node.id.clone());

            match &node.kind {
                NodeKind::HttpRequest {
                    method,
                    url,
                    headers,
                    body,
                } => {
                    let url = render(url, &ctx);
                    let body = body.as_ref().map(|b| render(b, &ctx));
                    let headers: BTreeMap<String, String> = headers
                        .iter()
                        .map(|(k, v)| (k.clone(), render(v, &ctx)))
                        .collect();
                    let output: Value = run
                        .step(node.id.as_str(), async {
                            send_http(*method, &url, &headers, body.as_deref()).await
                        })
                        .backoff([10.seconds(), 1.minutes(), 5.minutes()])
                        .await?;
                    ctx["steps"][node.id.as_str()] = output;
                }

                NodeKind::Delay { amount, unit } => {
                    let n = i64::from(*amount);
                    match unit {
                        DelayUnit::Seconds => run.sleep(n.seconds()).await?,
                        DelayUnit::Minutes => run.sleep(n.minutes()).await?,
                        DelayUnit::Hours => run.sleep(n.hours()).await?,
                        DelayUnit::Days => run.sleep(n.days()).await?,
                    }
                }

                NodeKind::Condition { left, op, right } => {
                    if !evaluate(&render(left, &ctx), op, &render(right, &ctx)) {
                        return Ok(format!("stopped at {}", node.id));
                    }
                }

                NodeKind::Approval {
                    message,
                    notify_url,
                    timeout_hours,
                } => {
                    let decision = run.wait::<String>();
                    let approve = decision
                        .resume_url("approved")?
                        .respond(approvals::decided, node.id.clone())?
                        .to_string();
                    let reject = decision
                        .resume_url("rejected")?
                        .respond(approvals::decided, node.id.clone())?
                        .to_string();
                    run.set_attribute("approve_url", approve.clone());
                    run.set_attribute("reject_url", reject.clone());

                    if let Some(target) = notify_url {
                        let target = render(target, &ctx);
                        let text = format!(
                            "{}\nApprove: {approve}\nReject: {reject}",
                            render(message, &ctx)
                        );
                        let step_name = format!("{}:notify", node.id);
                        run.step(step_name.as_str(), async {
                            send_http(
                                HttpMethod::Post,
                                &target,
                                &json_headers(),
                                Some(&json!({ "text": text }).to_string()),
                            )
                            .await
                        })
                        .backoff([10.seconds(), 1.minutes(), 5.minutes()])
                        .await?;
                    }

                    let answer: Option<String> = match timeout_hours {
                        Some(hours) => decision.timeout(i64::from(*hours).hours()).await?,
                        None => Some(decision.await?),
                    };
                    match answer.as_deref() {
                        Some("approved") => {
                            ctx["steps"][node.id.as_str()] = json!({ "decision": "approved" })
                        }
                        Some(_) => return Ok(format!("rejected at {}", node.id)),
                        None => return Ok(format!("expired at {}", node.id)),
                    }
                }

                NodeKind::WaitWebhook {
                    notify_url,
                    timeout_hours,
                } => {
                    let token = format!("flowrun.{}.{}", self.flow_run_id, node.id);
                    let url = workflow::webhook_url(token.as_str())?.to_string();
                    run.set_attribute("webhook_url", url.clone());

                    if let Some(target) = notify_url {
                        let target = render(target, &ctx);
                        let text = format!("Waiting for a webhook. POST JSON to: {url}");
                        let step_name = format!("{}:notify", node.id);
                        run.step(step_name.as_str(), async {
                            send_http(
                                HttpMethod::Post,
                                &target,
                                &json_headers(),
                                Some(&json!({ "text": text }).to_string()),
                            )
                            .await
                        })
                        .backoff([10.seconds(), 1.minutes(), 5.minutes()])
                        .await?;
                    }

                    let payload: Option<Value> = match timeout_hours {
                        Some(hours) => {
                            run.wait_for::<Value>(token.clone())
                                .timeout(i64::from(*hours).hours())
                                .await?
                        }
                        None => Some(run.wait_for::<Value>(token.clone()).await?),
                    };
                    match payload {
                        Some(value) => ctx["steps"][node.id.as_str()] = value,
                        None => return Ok(format!("expired at {}", node.id)),
                    }
                }
            }
        }

        Ok("completed".into())
    }
}

fn json_headers() -> BTreeMap<String, String> {
    BTreeMap::from([("Content-Type".to_string(), "application/json".to_string())])
}

/// One HTTP call. Runs inside a durable step: an `Err` triggers the step's backoff retries.
/// 4xx (except 408/429) are fatal: retrying cannot fix them.
async fn send_http(
    method: HttpMethod,
    url: &str,
    headers: &BTreeMap<String, String>,
    body: Option<&str>,
) -> laravel::Result<Value> {
    let mut request = match method {
        HttpMethod::Get => client::get(url),
        HttpMethod::Post => client::post(url),
        HttpMethod::Put => client::put(url),
        HttpMethod::Patch => client::patch(url),
        HttpMethod::Delete => client::delete(url),
    };
    let mut content_type = "application/json";
    for (key, value) in headers {
        if key.eq_ignore_ascii_case("content-type") {
            content_type = value.as_str();
        } else {
            request = request.header(key, value);
        }
    }
    if let Some(body) = body {
        request = request.body(body.to_owned(), content_type);
    }

    let response = request.timeout(15.seconds()).await?;

    let status = response.status().as_u16();
    let text: String = response.text().chars().take(8 * 1024).collect();

    if !(200..300).contains(&status) {
        let error = laravel::abort_with(status, format!("HTTP {status}"));
        return Err(
            if (400..500).contains(&status) && status != 408 && status != 429 {
                workflow::fatal(error)
            } else {
                error
            },
        );
    }

    let parsed = serde_json::from_str::<Value>(&text).unwrap_or(Value::String(text));
    Ok(json!({ "status": status, "body": parsed }))
}
