use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("team_id").references("teams").restrict_on_delete();
            table.string("project_type");
            table.string("name");
            table.string("slug");
            table.string("status");
            table
                .foreign_id("tenant_id")
                .nullable()
                .references("tenants")
                .restrict_on_delete();
            table
                .foreign_id("application_id")
                .nullable()
                .unique()
                .references("applications")
                .restrict_on_delete();
            table.string("contact_name");
            table.string("contact_email");
            table.string("github_repo").nullable();
            table.text("description");
            table.text("constitution");
            table.text("mvp_requirements");
            table.date("target_on").nullable();
            table.timestamp("opened_at");
            table.timestamp("delivered_at").nullable();
            table.big_integer("opened_by_user_id");
            table.soft_deletes();
            table.timestamps();
            table.unique(["team_id", "slug"]);
        })
        .await
}
