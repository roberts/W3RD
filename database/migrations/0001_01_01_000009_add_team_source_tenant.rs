use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("teams", |table| {
            table
                .foreign_id("source_tenant_id")
                .nullable()
                .references("tenants")
                .restrict_on_delete();
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX teams_chairman_source_tenant_unique ON teams (chairman_id, source_tenant_id) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
