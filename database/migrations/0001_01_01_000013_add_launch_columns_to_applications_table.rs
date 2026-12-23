use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("applications", |table| {
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table.string("team_name").nullable();
            table.string("team_slug").nullable();
            table.timestamp("submitted_at").nullable();
            table.string("specialty").nullable().change();
            table.string("objective").nullable().change();
        })
        .await
}
