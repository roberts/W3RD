use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitations", |table| {
            table.id();
            table
                .foreign_id("team_id")
                .references("teams")
                .restrict_on_delete();
            table.string("email");
            table.string("role_name");
            table
                .foreign_id("invited_by")
                .references("users")
                .restrict_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.soft_deletes();
            table.timestamps();
            table.index(["team_id", "email"]);
        })
        .await
}
