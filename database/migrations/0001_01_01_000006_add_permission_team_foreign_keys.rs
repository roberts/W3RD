use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table
                .foreign(["team_id"])
                .references("teams", ["id"])
                .restrict_on_delete();
        })
        .await?;

    tx.schema()
        .alter("model_has_roles", |table| {
            table
                .foreign(["team_id"])
                .references("teams", ["id"])
                .restrict_on_delete();
            table.timestamp("deleted_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("model_has_permissions", |table| {
            table
                .foreign(["team_id"])
                .references("teams", ["id"])
                .restrict_on_delete();
        })
        .await
}
