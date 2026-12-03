use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use app::models::{Flow, FlowRun, FlowVersion, User};
use app::workflows::RunFlow;

async fn make_run(graph: Value, trigger: Value) -> laravel::Result<FlowRun> {
    let user = User::factory().create().await?;
    let flow = create!(Flow {
        user_id: user.id,
        name: "Test".to_owned(),
        slug: format!("test-{}", user.id),
        webhook_secret: "secret".to_owned(),
        draft_graph: graph.to_string(),
    })
    .await?;
    let version = create!(FlowVersion {
        flow_id: flow.id,
        number: 1,
        graph: graph.to_string(),
    })
    .await?;
    create!(FlowRun {
        flow_id: flow.id,
        flow_version_id: version.id,
        source: "manual".to_owned(),
        trigger: trigger.to_string(),
    })
    .await
}

fn ok() -> Value {
    json!({ "status": 200, "body": {} })
}

#[laravel::test]
async fn http_delay_http_runs_in_order(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(
        json!({"version":1,"nodes":[
            {"id":"n1","type":"http_request","method":"POST","url":"https://example.com/a"},
            {"id":"n2","type":"delay","amount":5,"unit":"minutes"},
            {"id":"n3","type":"http_request","method":"POST","url":"https://example.com/b"}]}),
        json!({}),
    )
    .await?;

    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .with_step("n1", ok())
        .with_step("n3", ok())
        .await;

    run.assert_step_ran("n1").assert_sleeping();
    app.travel(5.minutes());
    run.advance().await;
    run.assert_step_ran("n3").assert_completed_with("completed");
    Ok(())
}

#[laravel::test]
async fn a_false_condition_stops_the_flow(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(
        json!({"version":1,"nodes":[
            {"id":"n1","type":"condition","left":"{{trigger.amount}}","op":"gt","right":"1000"},
            {"id":"n2","type":"http_request","method":"POST","url":"https://example.com/a"}]}),
        json!({"amount": 5}),
    )
    .await?;

    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .await;
    run.assert_completed_with("stopped at n1")
        .assert_step_not_ran("n2");
    Ok(())
}

fn approval_graph() -> Value {
    json!({"version":1,"nodes":[
        {"id":"n1","type":"approval","message":"ok?","timeout_hours":72},
        {"id":"n2","type":"http_request","method":"POST","url":"https://example.com/done"}]})
}

#[laravel::test]
async fn approval_approved_continues(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(approval_graph(), json!({})).await?;
    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .with_step("n2", ok())
        .await;
    let token = format!("{}.1", run.id());
    run.assert_waiting_for(&token);
    run.resume(&token, "approved").await;
    run.assert_step_ran("n2").assert_completed_with("completed");
    Ok(())
}

#[laravel::test]
async fn approval_rejected_ends_the_flow(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(approval_graph(), json!({})).await?;
    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .await;
    let token = format!("{}.1", run.id());
    run.resume(&token, "rejected").await;
    run.assert_completed_with("rejected at n1")
        .assert_step_not_ran("n2");
    Ok(())
}

#[laravel::test]
async fn approval_expires_after_its_timeout(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(approval_graph(), json!({})).await?;
    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .await;
    app.travel(73.hours());
    run.advance().await;
    run.assert_completed_with("expired at n1");
    Ok(())
}

#[laravel::test]
async fn approval_link_resumes_the_run_and_shows_the_decision_page(
    app: Application,
) -> laravel::Result<()> {
    let _fake = laravel::http::client::fake();
    let flow_run = make_run(approval_graph(), json!({})).await?;
    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .with_step("n2", ok())
        .await;

    let info = run.info().unwrap();
    let url = info.attributes().get("approve_url").cloned().unwrap();
    let path = url.strip_prefix("http://localhost").unwrap();

    app.get(path).await.assert_ok().assert_see("approved");
    run.advance().await;
    run.assert_completed_with("completed");
    // second click on the same link finds no open run
    app.get(path).await.assert_ok().assert_see("NotFound");
    Ok(())
}

#[laravel::test]
async fn wait_webhook_stores_the_posted_body(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(
        json!({"version":1,"nodes":[
            {"id":"n1","type":"wait_webhook","timeout_hours":48},
            {"id":"n2","type":"condition","left":"{{steps.n1.status}}","op":"eq","right":"paid"}]}),
        json!({}),
    )
    .await?;

    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .await;
    let token = format!("flowrun.{}.n1", flow_run.id);
    run.assert_waiting_for(&token);
    run.resume(&token, json!({"status": "paid"})).await;
    run.assert_completed_with("completed");
    Ok(())
}

#[laravel::test]
async fn editing_the_flow_does_not_change_a_sleeping_run(app: Application) -> laravel::Result<()> {
    let flow_run = make_run(
        json!({"version":1,"nodes":[
            {"id":"n1","type":"delay","amount":1,"unit":"hours"}]}),
        json!({}),
    )
    .await?;
    let run = app
        .workflow(RunFlow {
            flow_run_id: flow_run.id,
        })
        .await;
    run.assert_sleeping();

    // overwrite the stored version row after the run started: the recorded "load flow" step still wins
    let mut version = FlowVersion::find(flow_run.flow_version_id).await?.unwrap();
    laravel::model::update!(version { graph: r#"{"version":1,"nodes":[]}"#.to_owned() }).await?;

    app.travel(1.hours());
    run.advance().await;
    run.assert_completed_with("completed")
        .assert_step_ran("load flow");
    Ok(())
}
