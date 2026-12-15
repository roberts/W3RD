use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("teams", |table| {
            table
                .foreign_id("source_tenant_id")
                .nullable()
                .references("tenants")
                .restrict_on_delete();
            table.unique(["founded_by_user_id", "source_tenant_id"]);
        })
        .await
}
