use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("applications", |table| {
            table.id();
            table.foreign_id("team_id").references("teams").restrict_on_delete();
            table.foreign_id("tenant_id").references("tenants").restrict_on_delete();
            table.string("email");
            table.string("applicant_name");
            table.string("specialty");
            table.string("objective");
            table.string("x_username").nullable();
            table.string("github_username").nullable();
            table.json("campaign").nullable();
            table.string("form");
            table.json("step_two_answers").nullable();
            table.text("brief").nullable();
            table.string("status");
            table.string("tenant_type_at_approval").nullable();
            table
                .foreign_id("decided_by_user_id")
                .nullable()
                .references("users")
                .restrict_on_delete();
            table.timestamp("decided_at").nullable();
            table.timestamp("joined_at").nullable();
            table.timestamps();
            table.index(["tenant_id", "email", "status"]);
        })
        .await
}
