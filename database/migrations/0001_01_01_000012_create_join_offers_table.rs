use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("join_offers", |table| {
            table.id();
            table
                .foreign_id("application_id")
                .nullable()
                .references("applications")
                .restrict_on_delete();
            table
                .foreign_id("invitation_id")
                .nullable()
                .references("invitations")
                .restrict_on_delete();
            table.timestamp("expires_at");
            table.timestamp("replaced_at").nullable();
            table.timestamp("consumed_at").nullable();
            table.timestamps();
            table.check(
                "join_offers_one_parent",
                (col("application_id").is_not_null() & col("invitation_id").is_null())
                    | (col("application_id").is_null() & col("invitation_id").is_not_null()),
            );
        })
        .await
}
