use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::engine::graph::Graph;
use app::engine::signature;
use app::models::{Flow, FlowRun, FlowVersion, User};

#[laravel::test]
async fn guest_is_redirected_to_login(app: Application) -> laravel::Result<()> {
    app.get("/flows").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn user_can_create_a_flow(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/flows")
        .acting_as(&user)
        .json(json!({ "name": "Expense Approval" }))
        .await
        .assert_redirect();

    let flow = Flow::query()
        .filter(Flow::user_id.eq(user.id))
        .first()
        .await?
        .expect("flow created");

    assert_eq!(flow.draft_graph, Graph::empty_json());
    assert_eq!(flow.webhook_secret.len(), 64);
    assert!(flow.webhook_secret.chars().all(|c| c.is_ascii_hexdigit()));
    Ok(())
}

#[laravel::test]
async fn save_draft_validates_graph(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let flow = create!(Flow {
        user_id: user.id,
        name: "Draft Test".to_owned(),
        slug: format!("draft-test-{}", user.id),
        webhook_secret: "a".repeat(64),
        draft_graph: Graph::empty_json(),
    })
    .await?;

    // Duplicate step ids -> 422
    app.put(format!("/flows/{}/draft", flow.id))
        .acting_as(&user)
        .json(json!({
            "graph": {
                "version": 1,
                "nodes": [
                    { "id": "a", "type": "delay", "amount": 1, "unit": "minutes" },
                    { "id": "a", "type": "delay", "amount": 2, "unit": "minutes" }
                ]
            }
        }))
        .await
        .assert_unprocessable();

    // Private host -> 422
    app.put(format!("/flows/{}/draft", flow.id))
        .acting_as(&user)
        .json(json!({
            "graph": {
                "version": 1,
                "nodes": [
                    { "id": "a", "type": "http_request", "method": "GET", "url": "http://127.0.0.1/x" }
                ]
            }
        }))
        .await
        .assert_unprocessable();

    // Valid graph -> saved
    let valid = json!({
        "version": 1,
        "nodes": [
            { "id": "a", "type": "delay", "amount": 5, "unit": "minutes" }
        ]
    });
    app.put(format!("/flows/{}/draft", flow.id))
        .acting_as(&user)
        .json(json!({ "graph": valid }))
        .await
        .assert_redirect();

    let updated = Flow::find(flow.id).await?.unwrap();
    assert!(updated.draft_graph.contains("\"amount\":5"));
    Ok(())
}

#[laravel::test]
async fn another_user_cannot_access_or_mutate_flow(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let flow = create!(Flow {
        user_id: owner.id,
        name: "Private".to_owned(),
        slug: format!("private-{}", owner.id),
        webhook_secret: "b".repeat(64),
        draft_graph: Graph::empty_json(),
    })
    .await?;

    app.get(format!("/flows/{}", flow.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.put(format!("/flows/{}/draft", flow.id))
        .acting_as(&other)
        .json(json!({ "graph": { "version": 1, "nodes": [] } }))
        .await
        .assert_forbidden();

    app.post(format!("/flows/{}/publish", flow.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.post(format!("/flows/{}/runs", flow.id))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn publish_creates_incrementing_versions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let flow = create!(Flow {
        user_id: user.id,
        name: "Publishable".to_owned(),
        slug: format!("publishable-{}", user.id),
        webhook_secret: "c".repeat(64),
        draft_graph: Graph::empty_json(),
    })
    .await?;

    app.post(format!("/flows/{}/publish", flow.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let v1 = FlowVersion::query()
        .filter(FlowVersion::flow_id.eq(flow.id))
        .order_by(FlowVersion::number.desc())
        .first()
        .await?
        .unwrap();
    assert_eq!(v1.number, 1);

    app.post(format!("/flows/{}/publish", flow.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let v2 = FlowVersion::query()
        .filter(FlowVersion::flow_id.eq(flow.id))
        .order_by(FlowVersion::number.desc())
        .first()
        .await?
        .unwrap();
    assert_eq!(v2.number, 2);

    let refreshed = Flow::find(flow.id).await?.unwrap();
    assert_eq!(refreshed.published_version_id, Some(v2.id));
    Ok(())
}

#[laravel::test]
async fn running_unpublished_flow_returns_409(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let flow = create!(Flow {
        user_id: user.id,
        name: "Unpublished".to_owned(),
        slug: format!("unpublished-{}", user.id),
        webhook_secret: "d".repeat(64),
        draft_graph: Graph::empty_json(),
    })
    .await?;

    app.post(format!("/flows/{}/runs", flow.id))
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn webhook_verifies_signature_and_starts_run(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let secret = "e".repeat(64);
    let graph = json!({
        "version": 1,
        "nodes": [
            { "id": "wait", "type": "delay", "amount": 5, "unit": "minutes" }
        ]
    })
    .to_string();

    let mut flow = create!(Flow {
        user_id: user.id,
        name: "Hooked".to_owned(),
        slug: format!("hooked-{}", user.id),
        webhook_secret: secret.clone(),
        draft_graph: graph.clone(),
    })
    .await?;
    let version = create!(FlowVersion {
        flow_id: flow.id,
        number: 1,
        graph,
    })
    .await?;
    laravel::model::update!(flow {
        published_version_id: Some(version.id)
    })
    .await?;

    let url = format!("/api/hooks/{}", flow.slug);
    let body = r#"{"amount":1500}"#;

    // No header -> 401
    app.post(&url)
        .header("Content-Type", "application/json")
        .body(body)
        .await
        .assert_unauthorized();

    // Wrong signature -> 401
    app.post(&url)
        .header("Content-Type", "application/json")
        .header("X-Flowgate-Signature", "sha256=deadbeef")
        .body(body)
        .await
        .assert_unauthorized();

    // Non-object body with valid signature -> 400
    let array_body = "[1,2,3]";
    let array_sig = signature::sign(&secret, array_body.as_bytes());
    app.post(&url)
        .header("Content-Type", "application/json")
        .header("X-Flowgate-Signature", &array_sig)
        .body(array_body)
        .await
        .assert_status(400);

    // Valid signature -> 202 and 1 FlowRun with source = "webhook"
    let sig = signature::sign(&secret, body.as_bytes());
    app.post(&url)
        .header("Content-Type", "application/json")
        .header("X-Flowgate-Signature", &sig)
        .body(body)
        .await
        .assert_status(202);

    let runs = FlowRun::query()
        .filter(FlowRun::flow_id.eq(flow.id))
        .get()
        .await?;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].source, "webhook");
    Ok(())
}

#[laravel::test]
async fn from_template_creates_valid_flow_and_404s_unknown(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/flows/from-template/expense-approval")
        .acting_as(&user)
        .await
        .assert_redirect();

    let flow = Flow::query()
        .filter(Flow::user_id.eq(user.id))
        .first()
        .await?
        .expect("template flow created");
    let graph = Graph::parse(&flow.draft_graph).unwrap();
    assert!(graph.validate().is_ok());

    app.post("/flows/from-template/does-not-exist")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
