use laravel::auth::policy;
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::{FlowRun, FlowVersion, User};

#[model]
pub struct Flow {
    pub id: i64,
    pub user_id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[serde(skip)]
    pub webhook_secret: String,
    pub draft_graph: String,
    pub published_version_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub versions: HasMany<FlowVersion>,
    #[has_many]
    pub runs: HasMany<FlowRun>,
}

pub struct FlowPolicy;

#[policy]
impl FlowPolicy {
    pub fn manage(user: &User, flow: &Flow) -> bool {
        user.id == flow.user_id
    }
}
