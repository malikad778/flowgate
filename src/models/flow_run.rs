use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Flow;

#[model]
pub struct FlowRun {
    pub id: i64,
    pub flow_id: i64,
    pub flow_version_id: i64,
    pub source: String,
    pub trigger: String,
    pub workflow_run_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flow: BelongsTo<Flow>,
}
