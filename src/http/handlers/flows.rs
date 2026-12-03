use laravel::auth::Authenticated;
use laravel::http::Redirect;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use rand::RngCore;
use serde_json::{Value, json};

use crate::engine::graph::Graph;
use crate::engine::templates::TEMPLATES;
use crate::models::{Flow, FlowPolicy, FlowRun, FlowVersion, User};
use crate::services::start_run::start_run;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreFlow {
    #[validate(required, max_length(120))]
    pub name: String,
}

#[laravel::input]
pub struct SaveDraft {
    pub graph: Value,
}

#[laravel::input]
pub struct RunNow {
    pub payload: Option<Value>,
}

fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "flow".to_owned()
    } else {
        trimmed.chars().take(48).collect()
    }
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let flows = Flow::query()
        .filter(Flow::user_id.eq(user.id))
        .order_by(Flow::id.desc())
        .get()
        .await?;

    let templates: Vec<Value> = TEMPLATES
        .iter()
        .map(|(slug, name, description, _)| {
            json!({
                "slug": slug,
                "name": name,
                "description": description,
            })
        })
        .collect();

    Ok(inertia::render("Flows/Index", props! { flows, templates }))
}

pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let input: StoreFlow = request.validate().await?;
    let slug = format!("{}-{}", slugify(&input.name), random_hex(2));
    let webhook_secret = random_hex(32);
    let flow = create!(Flow {
        user_id: user.id,
        name: input.name,
        slug,
        webhook_secret,
        draft_graph: Graph::empty_json(),
    })
    .await?;

    Ok(Redirect::to(format!("/flows/{}", flow.id)))
}

pub async fn from_template(
    Params(slug): Params<String>,
    user: Authenticated<User>,
) -> laravel::Result<Redirect> {
    let (_, name, description, graph) = TEMPLATES
        .iter()
        .find(|(s, _, _, _)| *s == slug)
        .ok_or_else(|| laravel::abort(404))?;

    let flow_slug = format!("{}-{}", slugify(name), random_hex(2));
    let webhook_secret = random_hex(32);
    let flow = create!(Flow {
        user_id: user.id,
        name: (*name).to_owned(),
        slug: flow_slug,
        description: Some((*description).to_owned()),
        webhook_secret,
        draft_graph: (*graph).to_owned(),
    })
    .await?;

    Ok(Redirect::to(format!("/flows/{}", flow.id)))
}

pub async fn show(flow: Flow, user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(FlowPolicy::manage, &flow).await?;

    let draft_graph: Value = serde_json::from_str(&flow.draft_graph)
        .unwrap_or_else(|_| json!({ "version": 1, "nodes": [] }));
    let app_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://localhost:8000".to_owned());
    let webhook_url = format!("{}/api/hooks/{}", app_url.trim_end_matches('/'), flow.slug);

    let last_runs = FlowRun::query()
        .filter(FlowRun::flow_id.eq(flow.id))
        .order_by(FlowRun::id.desc())
        .limit(5)
        .get()
        .await?;

    let flow_prop = json!({
        "id": flow.id,
        "name": flow.name,
        "slug": flow.slug,
        "description": flow.description,
        "draft_graph": draft_graph,
        "published_version_id": flow.published_version_id,
    });

    Ok(inertia::render(
        "Flows/Show",
        props! {
            flow => flow_prop,
            webhook_url,
            webhook_secret => flow.webhook_secret,
            last_runs,
        },
    ))
}

pub async fn save_draft(flow: Flow, user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    user.authorize(FlowPolicy::manage, &flow).await?;
    let input: SaveDraft = request.parse()?;
    let graph: Graph = match serde_json::from_value(input.graph) {
        Ok(g) => g,
        Err(e) => laravel::validation::invalid!(graph => format!("invalid flow graph: {e}")),
    };
    if let Err(e) = graph.validate() {
        laravel::validation::invalid!(graph => e);
    }

    let mut flow = flow;
    let serialized = serde_json::to_string(&graph).expect("validated graph serializes");
    update!(flow {
        draft_graph: serialized
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn publish(flow: Flow, user: Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(FlowPolicy::manage, &flow).await?;
    let graph = Graph::parse(&flow.draft_graph).map_err(|e| laravel::abort_with(422, e))?;
    graph.validate().map_err(|e| laravel::abort_with(422, e))?;

    let mut flow = flow;
    laravel::db::transaction(async |_tx| {
        let count = FlowVersion::query()
            .filter(FlowVersion::flow_id.eq(flow.id))
            .count()
            .await?;
        let version = create!(FlowVersion {
            flow_id: flow.id,
            number: (count + 1) as i64,
            graph: flow.draft_graph.clone(),
        })
        .await?;
        update!(flow {
            published_version_id: Some(version.id)
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn run_now(flow: Flow, user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    user.authorize(FlowPolicy::manage, &flow).await?;
    let input: RunNow = request.parse()?;
    let payload = input.payload.unwrap_or_else(|| json!({}));
    if !payload.is_object() {
        return Err(laravel::abort_with(422, "payload must be a JSON object"));
    }
    if payload.to_string().len() > 64 * 1024 {
        return Err(laravel::abort_with(413, "payload too large"));
    }

    let flow_run = start_run(&flow, "manual", payload).await?;
    Ok(Redirect::to(format!("/runs/{}", flow_run.id)))
}

pub async fn destroy(flow: Flow, user: Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(FlowPolicy::manage, &flow).await?;
    flow.delete().await?;
    Ok(Redirect::to("/flows"))
}
