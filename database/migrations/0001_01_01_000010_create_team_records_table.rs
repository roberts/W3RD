use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("team_records", |table| {
            table.id();
            table
                .foreign_id("team_id")
                .references("teams")
                .restrict_on_delete();
            table
                .foreign_id("tenant_id")
                .nullable()
                .references("tenants")
                .restrict_on_delete();
            table.string("title");
            table.text("body");
            table.timestamps();
            table.index(["team_id"]);
        })
        .await
}
