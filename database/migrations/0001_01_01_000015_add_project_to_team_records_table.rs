use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("team_records", |table| {
            table
                .foreign_id("project_id")
                .nullable()
                .references("projects")
                .restrict_on_delete();
        })
        .await
}
