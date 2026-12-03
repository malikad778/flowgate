use laravel::auth::Authenticated;
use laravel::http::Redirect;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::workflow::{self, RunId};
use serde_json::{Value, json};

use crate::models::{Flow, FlowPolicy, FlowRun, User};

pub async fn index(flow: Flow, user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(FlowPolicy::manage, &flow).await?;

    let flow_runs = FlowRun::query()
        .filter(FlowRun::flow_id.eq(flow.id))
        .order_by(FlowRun::id.desc())
        .limit(50)
        .get()
        .await?;

    let mut runs = Vec::with_capacity(flow_runs.len());
    for fr in flow_runs {
        let status = match fr
            .workflow_run_id
            .as_deref()
            .and_then(|id| id.parse::<RunId>().ok())
        {
            Some(run_id) => workflow::find(run_id)
                .await?
                .map(|info| format!("{:?}", info.status()).to_lowercase())
                .unwrap_or_else(|| "unknown".to_owned()),
            None => "pending".to_owned(),
        };
        runs.push(json!({
            "id": fr.id,
            "source": fr.source,
            "created_at": fr.created_at,
            "status": status,
        }));
    }

    Ok(inertia::render(
        "Flows/Runs",
        props! {
            flow => json!({ "id": flow.id, "name": flow.name }),
            runs,
        },
    ))
}

pub async fn show(flow_run: FlowRun, user: Authenticated<User>) -> laravel::Result<Page> {
    let flow = Flow::find(flow_run.flow_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(FlowPolicy::manage, &flow).await?;

    let run_info = match flow_run
        .workflow_run_id
        .as_deref()
        .and_then(|id| id.parse::<RunId>().ok())
    {
        Some(run_id) => workflow::find(run_id).await?,
        None => None,
    };

    let run = run_info
        .as_ref()
        .map(|info| serde_json::to_value(info).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    let trigger: Value = serde_json::from_str(&flow_run.trigger).unwrap_or(Value::Null);

    Ok(inertia::render(
        "Runs/Show",
        props! {
            flow => json!({ "id": flow.id, "name": flow.name }),
            flow_run => json!({
                "id": flow_run.id,
                "source": flow_run.source,
                "created_at": flow_run.created_at,
            }),
            run,
            trigger,
        },
    ))
}

pub async fn cancel(flow_run: FlowRun, user: Authenticated<User>) -> laravel::Result<Redirect> {
    let flow = Flow::find(flow_run.flow_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(FlowPolicy::manage, &flow).await?;

    if let Some(run_id) = flow_run
        .workflow_run_id
        .as_deref()
        .and_then(|id| id.parse::<RunId>().ok())
    {
        workflow::cancel(run_id)
            .reason("cancelled by user")
            .await?;
    }

    Ok(Redirect::back())
}
