use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tenants", |table| {
            table.id();
            table
                .foreign_id("team_id")
                .references("teams")
                .restrict_on_delete();
            table.string("name");
            table.string("slug");
            table.string("tenant_type").default("member");
            table.string("domain").nullable().unique();
            table.string("github_repo").nullable();
            table.json("step_one_choices").nullable();
            table.json("step_two_choices").nullable();
            table.soft_deletes();
            table.timestamps();
            table.unique(["team_id", "slug"]);
        })
        .await
}
