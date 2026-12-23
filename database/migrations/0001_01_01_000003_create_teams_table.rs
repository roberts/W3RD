use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("address").nullable().unique();
            table.string("team_type").default("ordinary");
            table.string("enrollment").default("invite_only");
            table.boolean("is_primary").default(false);
            table.string("admin_host").nullable().unique();
            table.text("login_blurb").nullable();
            table.text("join_landing").nullable();
            table.timestamp("suspended_at").nullable();
            table.soft_deletes();
            table
                .foreign_id("chairman_id")
                .references("users")
                .restrict_on_delete();
            table
                .foreign_id("cmo_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table.timestamps();
        })
        .await?;

    tx.query("CREATE UNIQUE INDEX teams_one_primary ON teams (is_primary) WHERE is_primary")
        .statement()
        .await?;

    Ok(())
}
