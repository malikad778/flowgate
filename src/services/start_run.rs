use laravel::model::{create, update};
use serde_json::Value;

use crate::models::{Flow, FlowRun};
use crate::workflows::RunFlow;

pub async fn start_run(flow: &Flow, source: &str, trigger: Value) -> laravel::Result<FlowRun> {
    let version_id = flow
        .published_version_id
        .ok_or_else(|| laravel::abort_with(409, "Publish the flow before running it"))?;

    let mut flow_run = create!(FlowRun {
        flow_id: flow.id,
        flow_version_id: version_id,
        source: source.to_owned(),
        trigger: trigger.to_string(),
    })
    .await?;

    let run_id = RunFlow {
        flow_run_id: flow_run.id,
    }
    .start()
    .await?;
    update!(flow_run {
        workflow_run_id: Some(run_id.to_string())
    })
    .await?;
    Ok(flow_run)
}
