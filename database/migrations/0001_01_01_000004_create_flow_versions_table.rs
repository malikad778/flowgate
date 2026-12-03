use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flow_versions", |table| {
            table.id();
            table.foreign_id("flow_id").constrained().cascade_on_delete();
            table.integer("number");
            table.text("graph");
            table.timestamps();
            table.unique(["flow_id", "number"]);
        })
        .await
}
