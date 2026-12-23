use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("application_summaries", |table| {
            table.id();
            table.foreign_id("team_id").references("teams").restrict_on_delete();
            table.date("sent_on");
            table.timestamps();
            table.unique(["team_id", "sent_on"]);
        })
        .await
}
