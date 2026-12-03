use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("flows", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(120);
            table.string("slug").unique();
            table.text("description").nullable();
            table.string("webhook_secret").length(64);
            table.text("draft_graph");
            table.integer("published_version_id").nullable();
            table.timestamps();
        })
        .await
}
