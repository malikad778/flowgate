use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::Flow;

#[model]
pub struct FlowVersion {
    pub id: i64,
    pub flow_id: i64,
    pub number: i64,
    pub graph: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub flow: BelongsTo<Flow>,
}
