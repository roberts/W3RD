use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("email_verifications", |table| {
            table.id();
            table.string("provider");
            table.string("provider_id");
            table.string("name");
            table.string("email");
            table.timestamp("expires_at");
            table.timestamp("consumed_at").nullable();
            table.timestamps();
        })
        .await
}
