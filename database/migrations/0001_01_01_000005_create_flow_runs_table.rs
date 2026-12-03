use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flow_runs", |table| {
            table.id();
            table.foreign_id("flow_id").constrained().cascade_on_delete();
            table.integer("flow_version_id");
            table.string("source").length(16);
            table.text("trigger");
            table.string("workflow_run_id").nullable();
            table.timestamps();
            table.index(["flow_id", "created_at"]);
        })
        .await
}
